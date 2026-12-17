//! `/command:settings [/page:<id>]` — the TortoiseGit settings dialog (`CSettings`).

use crate::editor;
#[cfg(windows)]
mod credentials;
pub mod pages;
pub mod search;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

use koopagit_core::Repo;
use koopagit_core::gitconfig::{self, ConfigMap, ConfigScope, GitConfig};
use koopagit_core::launcher::Invocation;
use koopagit_core::settings::{Settings, keys};
use koopagit_core::{tempfiles, tools};
use koopagit_shell::menu::{bits, settings_entries};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use koopagit_core::hooks::{self, Hook, HookType};

use self::pages::{
    Action, ClearTarget, Env, HookField, Kind, Opt, Page, RemoteField, Special, Store, block_trust,
    block_trust_value, colorref_to_hex, hex_to_colorref, join_prog, split_prog,
};
use crate::{
    DialogResult, KvRow, MenuRow, OptRow, ResultRow, SectionRow, SettingsDialog, spawn_launcher,
    window_title,
};

/// Questions shown in the notice bar.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Pending {
    None,
    /// Confirm saving to a different level than the one being viewed.
    SaveTo,
    /// Disable tag fetching for a newly added remote?
    TagOpt,
    /// Overwrite an existing remote?
    Overwrite,
    /// Fetch the newly added remote?
    Fetch(String),
    /// Remove the selected remote?
    Remove(String),
}

/// View and edit state of a page with the config-source selector.
#[derive(Debug, Clone)]
struct GitPage {
    honor_project: bool,
    scope: ConfigScope,
    save_to: ConfigScope,
    values: HashMap<&'static str, Option<String>>,
    dirty: HashSet<&'static str>,
    /// Values were read; a page is filled the first time it is shown.
    filled: bool,
}

/// How the Remote page's notices show: upstream's balloon icons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notice {
    Info,
    Warning,
}

/// The Settings section (index) and level a Bugtraq Regex Tester was opened from.
type TesterTarget = (usize, ConfigScope);

#[derive(Debug, Clone, Default)]
struct RemoteEdit {
    list: Vec<String>,
    selected: Option<usize>,
    name: String,
    url: String,
    push_url: String,
    putty_key: String,
    tags: usize,
    push_default: bool,
    prune: Option<bool>,
    /// The fields edited since a remote was selected; save writes only these.
    changed: HashSet<RemoteField>,
    /// The name collides with another remote's fetch refspec.
    collides: bool,
    /// Show the hint for an empty remote list.
    hint: bool,
}

/// Every field "Add New/Save" writes for a new remote.
const REMOTE_FIELDS: [RemoteField; 7] = [
    RemoteField::Name,
    RemoteField::Url,
    RemoteField::PushUrl,
    RemoteField::PuttyKey,
    RemoteField::Tags,
    RemoteField::PushDefault,
    RemoteField::Prune,
];

/// The stored answer to the tag question: 6 Yes, 7 No (`IDYES`, `IDNO`).
const TAG_OPT_DECISION: &str = "TagOptNoTagsWarning";

const REMOTE_COLLIDES: &str =
    "This remote name collides with fetch refspec of other remotes\nPlease use another name";

const REMOTE_HINT: &str = "When you type the URL, the remote name will be automatically filled with \"origin\" if the remote name is empty, so you do not have to.";

const DONT_SHOW_AGAIN: &str = "Don't show this message again";

/// What a section's card draws besides its rows (`SectionRow.kind`).
const CARD_PLAIN: i32 = 0;
const CARD_CONFIG: i32 = 1;
const CARD_SIDE_LIST: i32 = 2;
const CARD_CONTEXT_MENU: i32 = 3;
const CARD_ADVANCED: i32 = 4;

struct State {
    /// The sections, category by category.
    pages: Vec<Page>,
    /// The category shown.
    current: usize,
    /// The section `/page:` asked for: the dialog opens scrolled to it.
    opened: usize,
    settings: Settings,
    reg_dirty: bool,
    cfg: GitConfig,
    /// One `git config --list -z` per level, read when a page first needs
    /// it, read again on a level click and dropped after every write.
    config: HashMap<ConfigScope, ConfigMap>,
    in_repo: bool,
    git: HashMap<usize, GitPage>,
    remote: RemoteEdit,
    /// The remote list was read (the Remote page was shown).
    remotes_loaded: bool,
    /// Opened with `/page:gitremote`: no "fetch newly added remote?" prompt.
    no_fetch: bool,
    pending: Pending,
    /// Answers already given during the current save.
    tag_answer: Option<bool>,
    overwrite_confirmed: bool,
    save_to_confirmed: bool,
    /// Built-in/external radio of program settings chosen in this session; an
    /// empty path cannot encode "external" on its own.
    prog_external: HashMap<&'static str, bool>,
    /// Hook Scripts page: all hooks, the selected one and the editor fields.
    hooks: Vec<Hook>,
    hook_selected: Option<usize>,
    hook_edit: Hook,
    /// Proxy / SSH values changed: rewrite `http.proxy` / `core.sshCommand` on apply.
    proxy_dirty: bool,
    ssh_dirty: bool,
    /// The Email page's "From": `<user.name> <<user.email>>`, or empty.
    sender: String,
    /// "Test" was clicked: open the Bugtraq Regex Tester with this value; its
    /// OK writes back into the page and level Test was clicked on.
    open_tester: Option<(TesterTarget, String)>,
    /// Everything the search field can find, built once.
    index: Vec<search::Entry>,
    /// The results of the current search text.
    hits: Vec<search::Hit>,
}

/// Where a chosen search result opens, as `open-result` takes it: `kind` 1
/// section `index` with the focus on row `focus`, 2 row `index`, 3 context
/// menu table row `index`, 4 Advanced row `index`, 5 section `index` with the
/// focus on the context menu table's first check box, 6 section `index` with
/// the focus on the first Advanced value, 7 the context menu table's
/// "Restore Default" button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Jump {
    kind: i32,
    index: i32,
    focus: i32,
}

/// `text` as markdown for `StyledText`, the `ranges` drawn underlined in
/// `accent`, the whole text in bold when `bold`.
fn styled(text: &str, ranges: &[std::ops::Range<usize>], bold: bool, accent: &str) -> String {
    fn escape(out: &mut String, part: &str) {
        for c in part.chars() {
            match c {
                '\n' | '\r' => out.push(' '),
                c if c.is_ascii_punctuation() => {
                    out.push('\\');
                    out.push(c);
                }
                c => out.push(c),
            }
        }
    }
    let mut out = String::new();
    if bold {
        out.push_str("**");
    }
    let mut at = 0;
    for r in ranges {
        escape(&mut out, &text[at..r.start]);
        out.push_str(&format!("<font color=\"{accent}\"><u>"));
        escape(&mut out, &text[r.clone()]);
        out.push_str("</u></font>");
        at = r.end;
    }
    escape(&mut out, &text[at..]);
    if bold {
        out.push_str("**");
    }
    out
}

fn styled_text(text: &str, ranges: &[std::ops::Range<usize>], bold: bool) -> slint::StyledText {
    // Theme.accent of the current style (theme.slint).
    let accent = match crate::window::theme_style() {
        1 => "#3a5ccc",
        2 => "#7b93f5",
        _ => "#0366d6",
    };
    let text = text.trim();
    slint::StyledText::from_markdown(&styled(text, ranges, bold, accent))
        .unwrap_or_else(|_| slint::StyledText::from_plain_text(text))
}

fn new_hook() -> Hook {
    Hook {
        kind: HookType::StartCommit,
        path: String::new(),
        command: String::new(),
        wait: true,
        show: true,
        enabled: true,
    }
}

fn hook_label(h: &Hook) -> String {
    format!(
        "{}{} | {} | {}",
        if h.enabled { "" } else { "(disabled) " },
        h.kind.label(),
        h.path,
        h.command
    )
}

fn scope_list(honor_project: bool) -> Vec<ConfigScope> {
    let mut v = vec![ConfigScope::Effective, ConfigScope::Local];
    if honor_project {
        v.push(ConfigScope::Project);
    }
    v.extend([ConfigScope::Global, ConfigScope::System]);
    v
}

impl State {
    fn new(
        repo: Option<&Repo>,
        settings: Settings,
        cfg: GitConfig,
        requested: Option<&str>,
    ) -> Self {
        let in_repo = repo.is_some();
        let env = Env {
            in_repo,
            git_version: cfg
                .run_git(&["--version".to_owned()])
                .map(|v| v.trim().trim_start_matches("git version ").to_owned())
                .unwrap_or_else(|_| "unknown".to_owned()),
            xdg_config_exists: gitconfig::xdg_config_file().is_some_and(|f| f.exists()),
            is_windows: cfg!(windows),
        };
        let sender = koopagit_core::misccmds::sender(
            cfg.get(ConfigScope::Effective, "user.name", false)
                .as_deref(),
            cfg.get(ConfigScope::Effective, "user.email", false)
                .as_deref(),
        )
        .unwrap_or_default();
        let pages = pages::pages(&env);
        let opened = pages::default_page(&pages, requested, in_repo);
        let mut st = State {
            current: pages[opened].category,
            opened,
            pages,
            settings,
            reg_dirty: false,
            cfg,
            config: HashMap::new(),
            in_repo,
            git: HashMap::new(),
            remote: RemoteEdit::default(),
            remotes_loaded: false,
            no_fetch: requested == Some("gitremote"),
            pending: Pending::None,
            tag_answer: None,
            overwrite_confirmed: false,
            save_to_confirmed: false,
            prog_external: HashMap::new(),
            hooks: Vec::new(),
            hook_selected: None,
            hook_edit: new_hook(),
            proxy_dirty: false,
            ssh_dirty: false,
            sender,
            open_tester: None,
            index: Vec::new(),
            hits: Vec::new(),
        };
        st.index = search::index(&st.pages);
        st.hooks = hooks::parse(&st.settings.string(hooks::SETTINGS_KEY, ""));
        for i in 0..st.pages.len() {
            if let Some(honor) = st.pages[i].config_source {
                let save_to = if in_repo {
                    ConfigScope::Local
                } else {
                    ConfigScope::Global
                };
                st.git.insert(
                    i,
                    GitPage {
                        honor_project: honor,
                        scope: ConfigScope::Effective,
                        save_to,
                        values: HashMap::new(),
                        dirty: HashSet::new(),
                        filled: false,
                    },
                );
            }
        }
        st.show_category(st.current);
        st
    }

    /// The sections of category `c`, as indices into `pages`.
    fn sections(&self, c: usize) -> Vec<usize> {
        (0..self.pages.len())
            .filter(|i| self.pages[*i].category == c)
            .collect()
    }

    /// Shows the category of section `page`.
    fn show_page(&mut self, page: usize) {
        let c = self.pages[page.min(self.pages.len() - 1)].category;
        self.show_category(c);
    }

    /// Searches for `text` and gives the result rows.
    fn search(&mut self, text: &str) -> Vec<ResultRow> {
        self.hits = search::search(&self.index, text);
        self.hits
            .iter()
            .map(|h| {
                let e = &self.index[h.entry];
                ResultRow {
                    label: styled_text(&e.label, &h.label, true),
                    help: styled_text(&e.help, &h.help, false),
                    location: e.location.as_str().into(),
                    key: e.key.as_str().into(),
                    available: e.available,
                }
            })
            .collect()
    }

    /// The line above the results.
    fn result_summary(&self, text: &str) -> String {
        let text = text.trim();
        match self.hits.len() {
            0 => format!("No settings match \u{201c}{text}\u{201d}."),
            1 => format!("1 setting matches \u{201c}{text}\u{201d}."),
            n => format!("{n} settings match \u{201c}{text}\u{201d}."),
        }
    }

    fn choosable(&self, i: usize) -> bool {
        self.hits
            .get(i)
            .is_some_and(|h| self.index[h.entry].available)
    }

    /// The first result that can be chosen, or -1.
    fn first_result(&self) -> i32 {
        (0..self.hits.len())
            .find(|i| self.choosable(*i))
            .map_or(-1, |i| i as i32)
    }

    /// The next result that can be chosen from `from`, down (`dir` 1) or up
    /// (-1); `from` when there is none.
    fn step_result(&self, from: i32, dir: i32) -> i32 {
        let mut i = from;
        loop {
            i += dir.signum();
            if i < 0 || i as usize >= self.hits.len() || dir == 0 {
                return from;
            }
            if self.choosable(i as usize) {
                return i;
            }
        }
    }

    /// Opens search result `i`: its category, and where the page goes.
    fn choose(&mut self, i: usize) -> Option<Jump> {
        if !self.choosable(i) {
            return None;
        }
        let target = self.index[self.hits[i].entry].target;
        self.hits.clear();
        let jump = |kind, index: usize, focus: i32| Jump {
            kind,
            index: index as i32,
            focus,
        };
        match target {
            search::Target::Section(p) => {
                self.show_page(p);
                let s = self.sections(self.current).iter().position(|x| *x == p)?;
                match self.pages[p].special {
                    Special::ContextMenu => return Some(jump(5, s, -1)),
                    Special::Advanced => return Some(jump(6, s, -1)),
                    _ => {}
                }
                let focus = self
                    .row_map()
                    .iter()
                    .position(|(sp, o)| {
                        *sp == p
                            && !matches!(self.pages[p].options[*o].kind, Kind::Group | Kind::Note)
                    })
                    .map_or(-1, |r| r as i32);
                Some(jump(1, s, focus))
            }
            search::Target::Option(p, o) => {
                self.show_page(p);
                let row = self.row_map().iter().position(|x| *x == (p, o))?;
                Some(jump(2, row, -1))
            }
            search::Target::MenuEntry(m) => {
                let p = self
                    .pages
                    .iter()
                    .position(|x| x.special == Special::ContextMenu)?;
                self.show_page(p);
                Some(jump(3, m, -1))
            }
            search::Target::MenuRestore => {
                let p = self
                    .pages
                    .iter()
                    .position(|x| x.special == Special::ContextMenu)?;
                self.show_page(p);
                Some(jump(7, 0, -1))
            }
            search::Target::Advanced(a) => {
                let p = self
                    .pages
                    .iter()
                    .position(|x| x.special == Special::Advanced)?;
                self.show_page(p);
                Some(jump(4, a, -1))
            }
            search::Target::None => None,
        }
    }

    /// Makes category `c` current and fills each of its sections the first
    /// time it is shown.
    fn show_category(&mut self, c: usize) {
        self.current = c.min(pages::categories().len() - 1);
        for page in self.sections(self.current) {
            self.fill_section(page);
        }
        // The hint shows each time the category opens on an empty list.
        self.remote.hint = self.special_section(Special::Remote).is_some()
            && self.remote.list.is_empty()
            && self.remote.name.is_empty();
    }

    /// The section of the current category with `special`, if any.
    fn special_section(&self, special: Special) -> Option<usize> {
        self.sections(self.current)
            .into_iter()
            .find(|i| self.pages[*i].special == special)
    }

    /// The section of the current category with the config-source selector.
    fn config_section(&self) -> Option<usize> {
        self.sections(self.current)
            .into_iter()
            .find(|i| self.git.contains_key(i))
    }

    /// Fills `page` the first time its category is shown.
    fn fill_section(&mut self, page: usize) {
        if self.git.get(&page).is_some_and(|g| !g.filled) {
            self.load_git(page);
            // Git page: with no identity at all, start on the Global level.
            if self.pages[page].id == "gitconfig" {
                let g = &self.git[&page];
                let empty = |k| {
                    g.values
                        .get(k)
                        .cloned()
                        .flatten()
                        .unwrap_or_default()
                        .is_empty()
                };
                if empty("user.name") && empty("user.email") {
                    self.set_scope(page, ConfigScope::Global);
                }
            }
        }
        if self.pages[page].special == Special::Remote && !self.remotes_loaded {
            self.remotes_loaded = true;
            self.reload_remotes(None);
        }
    }

    /// The Remote page's notice without buttons: the collision warning, else
    /// the empty-list hint.
    fn remote_notice(&self) -> Option<(&'static str, Notice)> {
        self.special_section(Special::Remote)?;
        if self.remote.collides {
            Some((REMOTE_COLLIDES, Notice::Warning))
        } else if self.remote.hint {
            Some((REMOTE_HINT, Notice::Info))
        } else {
            None
        }
    }

    /// Checks the name against the Local config's refspecs.
    fn check_collision(&mut self) {
        let name = self.remote.name.trim().to_owned();
        self.remote.collides = !name.is_empty()
            && gitconfig::remote_name_collides(self.level(ConfigScope::Local), &name);
    }

    /// Marks a remote field edited; the hint goes away at the first edit.
    fn remote_changed(&mut self, field: RemoteField) {
        self.remote.changed.insert(field);
        self.remote.hint = false;
    }

    /// The map of one level, read on first use.
    fn level(&mut self, scope: ConfigScope) -> &ConfigMap {
        let cfg = &self.cfg;
        self.config.entry(scope).or_insert_with(|| cfg.list(scope))
    }

    /// The value of `key` at `scope`, as [`GitConfig::get`] returns it:
    /// for Effective with `honor_project`, Local, then `.tgitconfig`, then
    /// the rest, the order the Commit dialog reads project properties in.
    fn config_value(&mut self, scope: ConfigScope, key: &str, honor: bool) -> Option<String> {
        if scope == ConfigScope::Effective && honor && self.in_repo {
            return [ConfigScope::Local, ConfigScope::Project, scope]
                .into_iter()
                .find_map(|s| self.level(s).get(key).map(str::to_owned));
        }
        self.level(scope).get(key).map(str::to_owned)
    }

    /// Forgets every level after a write; the next read loads it again.
    fn drop_config_cache(&mut self) {
        self.config.clear();
    }

    fn load_git(&mut self, page: usize) {
        let Some(g) = self.git.get(&page) else { return };
        let (scope, honor) = (g.scope, g.honor_project);
        let keys: Vec<&'static str> = self.pages[page]
            .options
            .iter()
            .filter_map(|o| match o.store {
                Store::Git(key) => Some(key),
                _ => None,
            })
            .collect();
        let values = keys
            .into_iter()
            .map(|key| (key, self.config_value(scope, key, honor)))
            .collect();
        let g = self.git.get_mut(&page).expect("git page");
        g.values = values;
        g.dirty.clear();
        g.filled = true;
    }

    fn set_scope(&mut self, page: usize, scope: ConfigScope) {
        if let Some(g) = self.git.get_mut(&page) {
            g.scope = scope;
            if matches!(
                scope,
                ConfigScope::Local | ConfigScope::Project | ConfigScope::Global
            ) {
                g.save_to = scope;
            }
        }
        // A click reads the level again, so edits made in an editor show up;
        // Effective on a page that honors `.tgitconfig` reads it again too.
        self.config.remove(&scope);
        if scope == ConfigScope::Effective && self.git.get(&page).is_some_and(|g| g.honor_project) {
            self.config.remove(&ConfigScope::Local);
            self.config.remove(&ConfigScope::Project);
        }
        self.load_git(page);
    }

    fn save_to_list(&self, honor: bool) -> Vec<ConfigScope> {
        let mut v = Vec::new();
        if self.in_repo {
            v.push(ConfigScope::Local);
            if honor {
                v.push(ConfigScope::Project);
            }
        }
        v.push(ConfigScope::Global);
        v
    }

    fn menu_mask(&self, ext: bool) -> u64 {
        let (lo, hi, def) = if ext {
            (
                keys::CONTEXT_MENU_EXT_ENTRIES_LOW,
                keys::CONTEXT_MENU_EXT_ENTRIES_HIGH,
                bits::DEFAULT_EXT,
            )
        } else {
            (
                keys::CONTEXT_MENU_ENTRIES,
                keys::CONTEXT_MENU_ENTRIES_HIGH,
                bits::DEFAULT_TOP,
            )
        };
        u64::from(self.settings.dword(lo, def as u32))
            | (u64::from(self.settings.dword(hi, (def >> 32) as u32)) << 32)
    }

    fn set_menu_mask(&mut self, ext: bool, mask: u64) {
        let (lo, hi) = if ext {
            (
                keys::CONTEXT_MENU_EXT_ENTRIES_LOW,
                keys::CONTEXT_MENU_EXT_ENTRIES_HIGH,
            )
        } else {
            (keys::CONTEXT_MENU_ENTRIES, keys::CONTEXT_MENU_ENTRIES_HIGH)
        };
        self.settings.set(lo, mask as u32);
        self.settings.set(hi, (mask >> 32) as u32);
        self.reg_dirty = true;
    }

    /// The context menu table: one row per entry, with both masks.
    fn menu_rows(&self) -> Vec<MenuRow> {
        let (top, shift) = (self.menu_mask(false), self.menu_mask(true));
        settings_entries()
            .into_iter()
            .map(|(bit, label, help)| MenuRow {
                label: label.into(),
                help: help.into(),
                top: top & bit != 0,
                shift: shift & bit != 0,
            })
            .collect()
    }

    /// Ticks or clears entry `i` in the "Top level" column, or in the "Only
    /// with Shift" column when `shift`.
    fn menu_toggle(&mut self, i: usize, shift: bool, on: bool) {
        let Some((bit, _, _)) = settings_entries().get(i).cloned() else {
            return;
        };
        let mask = self.menu_mask(shift);
        self.set_menu_mask(shift, if on { mask | bit } else { mask & !bit });
    }

    /// "Restore Default" of the context menu: both masks.
    fn menu_restore(&mut self) {
        self.set_menu_mask(false, bits::DEFAULT_TOP);
        self.set_menu_mask(true, bits::DEFAULT_EXT);
    }

    /// The preview of the right-click menu for a changed file, `README.md`, in
    /// a repository on branch `main`, built from the unsaved masks; with Shift
    /// held when `shift`. Gives the top-level labels and the submenu labels,
    /// without `&`; a separator is an empty string.
    fn menu_preview(&self, shift: bool) -> (Vec<String>, Vec<String>) {
        use koopagit_shell::flags::{EXTENDED, INGIT, ONLYONE};
        use koopagit_shell::menu::{MenuSettings, Node, Selection, build, strip_accelerators};
        let sel = Selection {
            flags: INGIT | ONLYONE | if shift { EXTENDED } else { 0 },
            items: vec![PathBuf::from("/repo/README.md")],
            branch: Some("main".into()),
            ..Default::default()
        };
        let mut ms = MenuSettings::from_settings(&self.settings);
        ms.diff_later = None;
        let menu = build(&sel, &ms);
        let labels = |nodes: &[Node]| -> Vec<String> {
            nodes
                .iter()
                .map(|n| match n {
                    Node::Item { label, .. } | Node::Submenu { label, .. } => {
                        strip_accelerators(label)
                    }
                    Node::Separator => String::new(),
                })
                .collect()
        };
        (labels(&menu.top), labels(&menu.submenu))
    }

    fn prog_is_external(&self, key: &'static str) -> bool {
        self.prog_external
            .get(key)
            .copied()
            .unwrap_or_else(|| split_prog(&self.reg(key, "")).0)
    }

    fn reg(&self, key: &str, default: &str) -> String {
        self.settings.string(key, default)
    }

    /// The config-source state of the current category's config section.
    fn git_page(&self) -> Option<&GitPage> {
        self.config_section().and_then(|p| self.git.get(&p))
    }

    fn clear_count(&self, t: ClearTarget) -> usize {
        match t {
            ClearTarget::UrlHistory => pages::URL_HISTORY_KEYS
                .iter()
                .map(|k| self.settings.count_prefix(k))
                .sum(),
            ClearTarget::LogMessages => self
                .settings
                .keys()
                .filter(|k| k.starts_with(r"History\commit"))
                .count(),
            ClearTarget::DialogSizes => self.settings.count_prefix(r"TortoiseProc\ResizableState"),
            ClearTarget::StoredDecisions => pages::STORED_DECISIONS
                .iter()
                .filter(|k| self.settings.get(k).is_some())
                .count(),
            ClearTarget::TempFiles => tempfiles::clear_count(&tools::temp_dir()),
            #[cfg(windows)]
            ClearTarget::Authentication => credentials::count(),
            // Upstream's button is always disabled: KoopaGit has no log cache.
            ClearTarget::LogCache => 0,
            #[cfg(not(windows))]
            ClearTarget::Authentication => 0,
        }
    }

    /// Saved Data "Clear": removes the keys and writes only those, like
    /// upstream clears at once. Other edits of the session stay unsaved.
    fn clear(&mut self, t: ClearTarget) -> Result<(), String> {
        let pick: Box<dyn Fn(&str) -> bool> = match t {
            ClearTarget::UrlHistory => {
                for k in pages::URL_HISTORY_KEYS {
                    self.settings.remove_prefix(k);
                }
                Box::new(|k: &str| {
                    pages::URL_HISTORY_KEYS
                        .iter()
                        .any(|p| k.starts_with(&format!("{p}\\")))
                })
            }
            ClearTarget::LogMessages => {
                let keys: Vec<String> = self
                    .settings
                    .keys()
                    .filter(|k| k.starts_with(r"History\commit"))
                    .map(str::to_owned)
                    .collect();
                for k in keys {
                    self.settings.remove(&k);
                }
                Box::new(|k: &str| k.starts_with(r"History\commit"))
            }
            ClearTarget::DialogSizes => {
                self.settings.remove_prefix(r"TortoiseProc\ResizableState");
                Box::new(|k: &str| k.starts_with(r"TortoiseProc\ResizableState\"))
            }
            ClearTarget::StoredDecisions => {
                for k in pages::STORED_DECISIONS {
                    self.settings.remove(k);
                }
                Box::new(|k: &str| pages::STORED_DECISIONS.contains(&k))
            }
            ClearTarget::TempFiles => {
                tempfiles::clear(&tools::temp_dir());
                return Ok(());
            }
            #[cfg(windows)]
            ClearTarget::Authentication => return credentials::clear(),
            ClearTarget::LogCache => return Ok(()),
            #[cfg(not(windows))]
            ClearTarget::Authentication => return Ok(()),
        };
        self.settings.save_where(pick).map_err(|e| e.to_string())
    }

    /// Maps a row of [`State::rows`] to its (section, option): every option
    /// of the current category's sections, without the unavailable ones.
    fn row_map(&self) -> Vec<(usize, usize)> {
        self.sections(self.current)
            .into_iter()
            .flat_map(|p| {
                self.pages[p]
                    .options
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| !o.unavailable)
                    .map(move |(i, _)| (p, i))
            })
            .collect()
    }

    /// The section and option of row `i`.
    fn opt_at(&self, i: usize) -> Option<(usize, Opt)> {
        let (p, o) = *self.row_map().get(i)?;
        Some((p, self.pages[p].options[o].clone()))
    }

    /// The rows of the current category's sections.
    fn rows(&self) -> Vec<OptRow> {
        let sections = self.sections(self.current);
        let cache_default = self.reg("CacheType", "1") == "1";
        self.row_map()
            .into_iter()
            .map(|(p, o)| {
                let git = self.git.get(&p);
                let read_only = git.is_some_and(|g| {
                    matches!(g.scope, ConfigScope::Effective | ConfigScope::System)
                });
                let mut row = self.row(&self.pages[p].options[o], git, read_only, cache_default);
                row.section = sections.iter().position(|s| *s == p).unwrap_or(0) as i32;
                row
            })
            .collect()
    }

    /// The cards of the current category.
    fn section_rows(&self) -> Vec<SectionRow> {
        self.sections(self.current)
            .into_iter()
            .map(|p| {
                let page = &self.pages[p];
                SectionRow {
                    title: page.label.into(),
                    description: page.description.into(),
                    kind: match page.special {
                        _ if page.config_source.is_some() => CARD_CONFIG,
                        Special::Remote | Special::Hooks => CARD_SIDE_LIST,
                        Special::ContextMenu => CARD_CONTEXT_MENU,
                        Special::Advanced => CARD_ADVANCED,
                        Special::None => CARD_PLAIN,
                    },
                }
            })
            .collect()
    }

    fn row(
        &self,
        opt: &Opt,
        git: Option<&GitPage>,
        read_only: bool,
        cache_default: bool,
    ) -> OptRow {
        let mut row = OptRow {
            kind: kind_code(&opt.kind),
            label: opt.label.clone().into(),
            help: opt.help.into(),
            section: 0,
            text: SharedString::new(),
            checked: false,
            tri: 2,
            index: 0,
            choices: ModelRc::default(),
            enabled: !opt.needs_repo || self.in_repo,
            inherit_visible: false,
            inherited: false,
            swatch: slint::Color::from_argb_u8(0, 0, 0, 0),
        };
        match &opt.kind {
            Kind::Combo { labels, .. } | Kind::Radio { labels, .. } => {
                let v: Vec<SharedString> = labels.iter().map(|l| l.as_str().into()).collect();
                row.choices = ModelRc::new(VecModel::from(v));
            }
            Kind::Clear(t) => {
                let n = self.clear_count(*t);
                row.text = n.to_string().into();
                row.enabled = n > 0;
            }
            _ => {}
        }
        self.fill_store(&mut row, opt, git, read_only, cache_default);
        if let Kind::Button(a) = &opt.kind {
            self.button_enabled(&mut row, *a, git, read_only);
        }
        row
    }

    /// The row's value from where the option is stored.
    fn fill_store(
        &self,
        row: &mut OptRow,
        opt: &Opt,
        git: Option<&GitPage>,
        read_only: bool,
        cache_default: bool,
    ) {
        match &opt.store {
            Store::None => {}
            Store::Sender => {
                row.text = self.sender.as_str().into();
                row.enabled = false;
            }
            Store::Reg(key, default) => {
                let v = self.reg(key, default);
                if matches!(*key, "UnversionedAsModified" | "TGitCacheRecurseSubmodules") {
                    row.enabled &= cache_default;
                }
                if opt.kind == Kind::Color {
                    let c: u32 = v.parse().unwrap_or(0);
                    row.text = colorref_to_hex(c).into();
                    row.swatch = slint::Color::from_rgb_u8(
                        (c & 0xFF) as u8,
                        ((c >> 8) & 0xFF) as u8,
                        ((c >> 16) & 0xFF) as u8,
                    );
                } else {
                    fill_value(row, &opt.kind, Some(&v), false);
                }
                if pages::PROXY_ENABLED != *key && key.contains("http-proxy-") {
                    row.enabled &= self.settings.bool(pages::PROXY_ENABLED, false);
                }
            }
            Store::Hook(field) => {
                let h = &self.hook_edit;
                match field {
                    HookField::Enabled => row.checked = h.enabled,
                    HookField::Type => {
                        row.index =
                            HookType::ALL.iter().position(|t| *t == h.kind).unwrap_or(0) as i32
                    }
                    HookField::ThisRepository => {
                        row.checked = self
                            .cfg
                            .workdir()
                            .is_some_and(|w| w.to_string_lossy() == h.path);
                    }
                    HookField::Path => row.text = h.path.as_str().into(),
                    HookField::Command => row.text = h.command.as_str().into(),
                    HookField::Wait => row.checked = h.wait,
                    HookField::Hide => row.checked = !h.show,
                }
            }
            Store::Git(key) => {
                let Some(g) = git else { return };
                let v = g.values.get(key).cloned().flatten();
                row.enabled &= !read_only;
                row.inherit_visible = opt.inherit;
                row.inherited = v.is_none();
                let shown = match (key, &v) {
                    (&"core.autocrlf", Some(raw)) => {
                        Some(gitconfig::normalize_combo(raw, &["input"]))
                    }
                    (&"core.safecrlf", Some(raw)) => {
                        Some(gitconfig::normalize_combo(raw, &["warn"]))
                    }
                    _ => v.clone(),
                };
                fill_value(row, &opt.kind, shown.as_deref(), true);
                if matches!(opt.kind, Kind::TriState)
                    && v.is_none()
                    && g.scope == ConfigScope::Effective
                {
                    // Git defaults when unset: core.quotepath true, fetch.prune false.
                    row.tri = i32::from(*key == "core.quotepath");
                }
            }
            Store::ProgMode(key) => row.index = i32::from(self.prog_is_external(key)),
            Store::ProgPath(key) => {
                row.text = split_prog(&self.reg(key, "")).1.into();
            }
            Store::BlockTrust(trust) => {
                let (block, t) = block_trust(self.settings.dword("MergeBlockTrustBehavior", 0));
                row.checked = if *trust { t } else { block };
                if *trust {
                    row.enabled &= block;
                }
            }
            Store::Remote(field) => {
                let r = &self.remote;
                match field {
                    RemoteField::Name => row.text = r.name.as_str().into(),
                    RemoteField::Url => row.text = r.url.as_str().into(),
                    RemoteField::PushUrl => row.text = r.push_url.as_str().into(),
                    RemoteField::PuttyKey => row.text = r.putty_key.as_str().into(),
                    RemoteField::Tags => row.index = r.tags as i32,
                    RemoteField::PushDefault => row.checked = r.push_default,
                    RemoteField::Prune => row.tri = tri_code(r.prune),
                }
            }
        }
    }

    /// Buttons that are enabled only in some states.
    fn button_enabled(&self, row: &mut OptRow, a: Action, git: Option<&GitPage>, read_only: bool) {
        match a {
            Action::RemoteRemove | Action::RemoteRename => {
                row.enabled &= self.remote.selected.is_some();
            }
            Action::HookRemove | Action::HookCopy => {
                row.enabled &= self.hook_selected.is_some();
            }
            // Test: not on a read-only level, and not while logregex inherits.
            Action::BugtraqTest => {
                row.enabled &= !read_only
                    && git.is_some_and(|g| {
                        g.values
                            .get("bugtraq.logregex")
                            .cloned()
                            .flatten()
                            .is_some()
                    });
            }
            // Upstream enables Show and Clear only while the log file exists.
            Action::ShowActionLog | Action::ClearActionLog => {
                row.enabled &= koopagit_core::actionlog::path().exists();
            }
            // KoopaGit does not raise its rights (docs/divergences.md).
            Action::EditSystemConfig => {
                row.enabled &= self
                    .cfg
                    .file_of(ConfigScope::System)
                    .is_some_and(|p| can_write(&p));
            }
            _ => {}
        }
    }

    // ----- edits -----

    fn edit_text(&mut self, i: usize, text: &str) {
        let Some((sec, opt)) = self.opt_at(i) else {
            return;
        };
        match opt.store {
            Store::Reg(key, _) if opt.kind == Kind::Color => {
                // Only complete `#RRGGBB` values are stored.
                if let Some(c) = hex_to_colorref(text) {
                    self.settings.set(key, c);
                    self.reg_dirty = true;
                }
            }
            Store::Reg(key, _) => {
                self.settings.set(key, text);
                self.reg_dirty = true;
                self.note_network_change(key);
            }
            Store::Hook(HookField::Path) => self.hook_edit.path = text.to_owned(),
            Store::Hook(HookField::Command) => self.hook_edit.command = text.to_owned(),
            Store::Git(key) => self.set_git(sec, key, Some(text.to_owned())),
            Store::ProgPath(key) => {
                let external = self.prog_is_external(key);
                self.settings.set(key, join_prog(external, text));
                self.reg_dirty = true;
            }
            Store::Remote(field) => {
                let r = &mut self.remote;
                let mut name_changed = field == RemoteField::Name;
                match field {
                    RemoteField::Name => r.name = text.to_owned(),
                    RemoteField::Url => {
                        r.url = text.to_owned();
                        // Typing a URL with no remotes and no name pre-fills "origin".
                        if r.name.is_empty() && r.list.is_empty() {
                            r.name = "origin".to_owned();
                            name_changed = true;
                        }
                    }
                    RemoteField::PushUrl => r.push_url = text.to_owned(),
                    RemoteField::PuttyKey => r.putty_key = text.to_owned(),
                    _ => {}
                }
                self.remote_changed(field);
                if name_changed {
                    self.remote_changed(RemoteField::Name);
                    self.check_collision();
                }
            }
            _ => {}
        }
    }

    fn edit_checked(&mut self, i: usize, checked: bool) {
        let Some((_, opt)) = self.opt_at(i) else {
            return;
        };
        match opt.store {
            Store::Reg(key, _) => {
                self.settings.set_bool(key, checked);
                self.reg_dirty = true;
                self.note_network_change(key);
            }
            Store::Hook(field) => {
                let h = &mut self.hook_edit;
                match field {
                    HookField::Enabled => h.enabled = checked,
                    HookField::Wait => h.wait = checked,
                    HookField::Hide => h.show = !checked,
                    HookField::ThisRepository => {
                        h.path = if checked {
                            self.cfg
                                .workdir()
                                .map(|w| w.to_string_lossy().into_owned())
                                .unwrap_or_default()
                        } else {
                            String::new()
                        };
                    }
                    _ => {}
                }
            }
            Store::BlockTrust(trust) => {
                let (mut block, mut t) =
                    block_trust(self.settings.dword("MergeBlockTrustBehavior", 0));
                if trust {
                    t = checked;
                } else {
                    block = checked;
                }
                self.settings
                    .set("MergeBlockTrustBehavior", block_trust_value(block, t));
                self.reg_dirty = true;
            }
            Store::Remote(RemoteField::PushDefault) => {
                self.remote.push_default = checked;
                self.remote_changed(RemoteField::PushDefault);
            }
            _ => {}
        }
    }

    fn edit_tri(&mut self, i: usize, tri: i32) {
        let Some((sec, opt)) = self.opt_at(i) else {
            return;
        };
        let value = match tri {
            1 => Some(true),
            0 => Some(false),
            _ => None,
        };
        match opt.store {
            Store::Git(key) => self.set_git(sec, key, value.map(|b| b.to_string())),
            Store::Remote(RemoteField::Prune) => {
                self.remote.prune = value;
                self.remote_changed(RemoteField::Prune);
            }
            _ => {}
        }
    }

    fn edit_index(&mut self, i: usize, index: usize) {
        let Some((sec, opt)) = self.opt_at(i) else {
            return;
        };
        let value = match &opt.kind {
            Kind::Combo {
                values: Some(v), ..
            }
            | Kind::Radio { values: v, .. } => v.get(index).cloned().unwrap_or_default(),
            _ => index.to_string(),
        };
        match opt.store {
            Store::Reg(key, _) => {
                self.settings.set(key, value);
                self.reg_dirty = true;
            }
            Store::Git(key) => self.set_git(sec, key, (!value.is_empty()).then_some(value)),
            Store::ProgMode(key) => {
                self.prog_external.insert(key, index == 1);
                let (_, path) = split_prog(&self.reg(key, ""));
                self.settings.set(key, join_prog(index == 1, &path));
                self.reg_dirty = true;
            }
            Store::Remote(RemoteField::Tags) => {
                self.remote.tags = index;
                self.remote_changed(RemoteField::Tags);
            }
            Store::Hook(HookField::Type) => {
                if let Some(t) = HookType::ALL.get(index) {
                    self.hook_edit.kind = *t;
                }
            }
            _ => {}
        }
    }

    fn note_network_change(&mut self, key: &str) {
        if key.contains("http-proxy-") {
            self.proxy_dirty = true;
        }
        if key == pages::SSH_CLIENT {
            self.ssh_dirty = true;
        }
    }

    // ----- hooks -----

    fn select_hook(&mut self, idx: Option<usize>) {
        self.hook_selected = idx.filter(|i| *i < self.hooks.len());
        self.hook_edit = self
            .hook_selected
            .map(|i| self.hooks[i].clone())
            .unwrap_or_else(new_hook);
    }

    fn store_hooks(&mut self) {
        self.settings
            .set(hooks::SETTINGS_KEY, hooks::serialize(&self.hooks));
        self.reg_dirty = true;
    }

    /// "Add New/Save": replaces the selected hook, or adds (replacing a hook
    /// with the same type and path, like `CHooks::Add`).
    fn save_hook(&mut self) -> Result<(), String> {
        let h = self.hook_edit.clone();
        if h.path.trim().is_empty() || h.command.trim().is_empty() {
            return Err("Both a path and a command line are required.".to_owned());
        }
        let idx = match self.hook_selected {
            Some(i) => {
                self.hooks[i] = h.clone();
                i
            }
            None => {
                self.hooks
                    .retain(|x| !(x.kind == h.kind && x.path == h.path));
                self.hooks.push(h.clone());
                self.hooks.len() - 1
            }
        };
        self.store_hooks();
        self.select_hook(Some(idx));
        Ok(())
    }

    fn remove_hook(&mut self) {
        if let Some(i) = self.hook_selected.take() {
            self.hooks.remove(i);
            self.store_hooks();
        }
        self.select_hook(None);
    }

    /// "Copy": the selected hook becomes a new, unsaved entry.
    fn copy_hook(&mut self) {
        self.hook_selected = None;
    }

    /// Writes `http.proxy` / `core.sshCommand` to the global git config
    /// (`SetProxyPage.cpp:224-270`).
    fn apply_network(&mut self) -> Result<(), String> {
        if self.proxy_dirty {
            let s = &self.settings;
            let url = koopagit_core::misccmds::proxy_url(
                s.bool(pages::PROXY_ENABLED, false),
                &s.string(pages::PROXY_HOST, ""),
                &s.string(pages::PROXY_PORT, ""),
                &s.string(pages::PROXY_USER, ""),
                &s.string(pages::PROXY_PASSWORD, ""),
            );
            self.cfg
                .store(ConfigScope::Global, "http.proxy", url.as_deref())
                .map_err(|e| format!("Saving http.proxy failed: {e}"))?;
            self.proxy_dirty = false;
        }
        if self.ssh_dirty {
            let ssh = self.settings.string(pages::SSH_CLIENT, "");
            let ssh = ssh.trim();
            self.cfg
                .store(
                    ConfigScope::Global,
                    "core.sshCommand",
                    (!ssh.is_empty()).then_some(ssh),
                )
                .map_err(|e| format!("Saving core.sshCommand failed: {e}"))?;
            self.ssh_dirty = false;
        }
        Ok(())
    }

    fn edit_inherit(&mut self, i: usize, inherit: bool) {
        let Some((
            sec,
            Opt {
                store: Store::Git(key),
                ..
            },
        )) = self.opt_at(i)
        else {
            return;
        };
        let current = self
            .git
            .get(&sec)
            .and_then(|g| g.values.get(key).cloned().flatten());
        self.set_git(
            sec,
            key,
            if inherit {
                None
            } else {
                Some(current.unwrap_or_default())
            },
        );
    }

    /// The `bugtraq.logregex` field of section `sec`.
    fn logregex(&self, sec: usize) -> String {
        self.git
            .get(&sec)
            .and_then(|g| g.values.get("bugtraq.logregex").cloned().flatten())
            .unwrap_or_default()
    }

    /// The tester's OK: the expressions go back into the field it was opened
    /// from, marked changed. Once that page shows another level, the field is
    /// gone and OK writes nothing.
    fn set_logregex(&mut self, (page, scope): TesterTarget, part: &str, id: &str) {
        if let Some(g) = self.git.get_mut(&page)
            && g.scope == scope
        {
            g.values
                .insert("bugtraq.logregex", Some(join_logregex(part, id)));
            g.dirty.insert("bugtraq.logregex");
        }
    }

    fn set_git(&mut self, sec: usize, key: &'static str, value: Option<String>) {
        if let Some(g) = self.git.get_mut(&sec) {
            g.values.insert(key, value);
            g.dirty.insert(key);
        }
    }

    /// The value an Advanced entry has now: the stored one, or the default.
    fn advanced_value(&self, e: &pages::AdvEntry) -> u32 {
        self.settings.dword(e.name, e.default)
    }

    /// The Advanced values KoopaGit reads, in upstream's order.
    fn advanced_entries() -> impl Iterator<Item = &'static pages::AdvEntry> {
        pages::ADVANCED.iter().filter(|e| e.read)
    }

    /// The shown Advanced values, each stored or at its default.
    fn advanced(&self) -> Vec<KvRow> {
        Self::advanced_entries()
            .map(|e| KvRow {
                key: e.name.into(),
                value: e.show(self.advanced_value(e)).into(),
                enabled: true,
                help: e.help.into(),
            })
            .collect()
    }

    /// An edit of shown Advanced value `i`: an empty text removes the value,
    /// a valid one is stored when it differs from the current value.
    fn edit_advanced(&mut self, i: usize, text: &str) -> Result<(), String> {
        let Some(e) = Self::advanced_entries().nth(i) else {
            return Ok(());
        };
        match e.parse(text.trim()) {
            Err(()) => Err(format!("Invalid value for {}.", e.name)),
            Ok(None) => {
                if self.settings.get(e.name).is_some() {
                    self.settings.remove(e.name);
                    self.reg_dirty = true;
                }
                Ok(())
            }
            Ok(Some(v)) => {
                if v != self.advanced_value(e) {
                    self.settings.set(e.name, v);
                    self.reg_dirty = true;
                }
                Ok(())
            }
        }
    }

    // ----- remotes -----

    fn reload_remotes(&mut self, select: Option<&str>) {
        if !self.in_repo {
            return;
        }
        self.remote.list = self.cfg.remotes();
        // The list is read fresh, so the remotes' keys must be too.
        self.config.remove(&ConfigScope::Local);
        let idx = select.and_then(|s| self.remote.list.iter().position(|r| r == s));
        self.select_remote(idx);
    }

    fn select_remote(&mut self, idx: Option<usize>) {
        let name = idx.and_then(|i| self.remote.list.get(i).cloned());
        if name.is_some() {
            self.level(ConfigScope::Local);
        }
        let local = self.config.get(&ConfigScope::Local);
        let get = |k: String| local.and_then(|m| m.get(&k)).map(str::to_owned);
        let r = match &name {
            Some(n) => RemoteEdit {
                list: std::mem::take(&mut self.remote.list),
                selected: idx,
                name: n.clone(),
                url: get(format!("remote.{n}.url")).unwrap_or_default(),
                push_url: get(format!("remote.{n}.pushurl")).unwrap_or_default(),
                putty_key: get(format!("remote.{n}.puttykeyfile")).unwrap_or_default(),
                tags: gitconfig::tagopt_index(get(format!("remote.{n}.tagopt")).as_deref()),
                push_default: get("remote.pushdefault".to_owned()).as_deref() == Some(n.as_str()),
                prune: gitconfig::tristate(get(format!("remote.{n}.prune")).as_deref()),
                ..Default::default()
            },
            None => RemoteEdit {
                list: std::mem::take(&mut self.remote.list),
                ..Default::default()
            },
        };
        self.remote = r;
        self.check_collision();
    }

    /// "Add New/Save" (`CSettingGitRemote::Save`). Returns an error message, or
    /// sets [`State::pending`] when a question must be answered first.
    fn save_remote(&mut self) -> Result<(), String> {
        let name = self.remote.name.trim().to_owned();
        let url = self.remote.url.trim().replace('\\', "/");
        if name.is_empty() {
            return Err("Remote name must not be empty.".to_owned());
        }
        if url.is_empty() {
            return Err("Remote URL must not be empty.".to_owned());
        }
        let exists = self.remote.list.contains(&name);
        let is_selected = self
            .remote
            .selected
            .and_then(|i| self.remote.list.get(i))
            .is_some_and(|s| *s == name);
        if exists && !is_selected && !self.overwrite_confirmed {
            self.pending = Pending::Overwrite;
            return Ok(());
        }
        let added = !exists;
        // A new remote writes every field; a selected one only the edited ones.
        if added || self.remote.selected.is_none() {
            self.remote.changed.extend(REMOTE_FIELDS);
        }
        if added && !self.remote.list.is_empty() && self.remote.tags != 1 {
            let stored = match self.settings.dword(TAG_OPT_DECISION, 0) {
                6 => Some(true),
                7 => Some(false),
                _ => None,
            };
            match self.tag_answer.or(stored) {
                None => {
                    self.pending = Pending::TagOpt;
                    return Ok(());
                }
                Some(true) => self.remote.tags = 1,
                Some(false) => {}
            }
        }
        let written = self.write_remote(&name, &url, added);
        self.drop_config_cache();
        written?;
        self.tag_answer = None;
        self.overwrite_confirmed = false;
        self.reload_remotes(Some(&name));
        if added && !self.no_fetch {
            self.pending = Pending::Fetch(name);
        }
        Ok(())
    }

    /// The answer to the tag question. With "Don't show this message again"
    /// ticked, it is stored at once, as upstream's `CMessageBox::ShowCheck`.
    fn answer_tag(&mut self, yes: bool, remember: bool) -> Result<(), String> {
        if remember {
            self.settings.set(TAG_OPT_DECISION, if yes { 6 } else { 7 });
            self.settings
                .save_where(|k| k == TAG_OPT_DECISION)
                .map_err(|e| e.to_string())?;
        }
        self.tag_answer = Some(yes);
        self.save_remote()
    }

    /// The git writes of "Add New/Save": `git remote add` for a new remote,
    /// then the edited fields' keys at the Local level.
    fn write_remote(&self, name: &str, url: &str, added: bool) -> Result<(), String> {
        if added {
            self.cfg
                .run_git(&gitconfig::remote_add(name, url))
                .map_err(|e| e.to_string())?;
        }
        let r = self.remote.clone();
        let set = |key: String, value: Option<&str>| -> Result<(), String> {
            self.cfg
                .store(ConfigScope::Local, &key, value)
                .map_err(|_| {
                    format!(
                        "Saving config failed (key: \"{key}\", value: \"{}\").",
                        value.unwrap_or_default()
                    )
                })
        };
        let changed = |f: RemoteField| r.changed.contains(&f);
        // `git remote add` wrote the URL.
        if changed(RemoteField::Url) && !added {
            set(format!("remote.{name}.url"), Some(url))?;
        }
        if changed(RemoteField::PushUrl) {
            set(
                format!("remote.{name}.pushurl"),
                (!r.push_url.trim().is_empty()).then(|| r.push_url.trim()),
            )?;
        }
        if cfg!(windows) && changed(RemoteField::PuttyKey) {
            set(
                format!("remote.{name}.puttykeyfile"),
                (!r.putty_key.trim().is_empty()).then(|| r.putty_key.trim()),
            )?;
        }
        if changed(RemoteField::Tags) {
            set(
                format!("remote.{name}.tagopt"),
                gitconfig::tagopt_value(r.tags),
            )?;
        }
        if changed(RemoteField::Prune) {
            let prune = r.prune.map(|b| b.to_string());
            set(format!("remote.{name}.prune"), prune.as_deref())?;
        }
        if changed(RemoteField::PushDefault) {
            let current_default = self
                .cfg
                .get(ConfigScope::Local, "remote.pushdefault", false);
            if r.push_default {
                set("remote.pushdefault".to_owned(), Some(name))?;
            } else if current_default.as_deref() == Some(name) {
                set("remote.pushdefault".to_owned(), None)?;
            }
        }
        Ok(())
    }

    fn rename_remote(&mut self) -> Result<(), String> {
        let Some(old) = self
            .remote
            .selected
            .and_then(|i| self.remote.list.get(i).cloned())
        else {
            return Ok(());
        };
        let new = self.remote.name.trim().to_owned();
        if new.is_empty() {
            return Err("Remote name must not be empty.".to_owned());
        }
        if new != old {
            self.cfg
                .run_git(&gitconfig::remote_rename(&old, &new))
                .map_err(|e| e.to_string())?;
            self.drop_config_cache();
        }
        self.reload_remotes(Some(&new));
        Ok(())
    }

    fn remove_remote(&mut self, name: &str) -> Result<(), String> {
        self.cfg
            .run_git(&gitconfig::remote_remove(name))
            .map_err(|e| e.to_string())?;
        self.drop_config_cache();
        self.reload_remotes(None);
        Ok(())
    }

    // ----- apply -----

    fn dirty(&self) -> bool {
        self.reg_dirty
            || !self.remote.changed.is_empty()
            || self.git.values().any(|g| !g.dirty.is_empty())
    }

    /// Writes all pending changes. Sets [`Pending::SaveTo`] instead when a git
    /// page is saved to a different level than the one viewed.
    fn apply(&mut self) -> Result<(), String> {
        if !self.save_to_confirmed {
            let mismatch = self.git.values().any(|g| {
                !g.dirty.is_empty() && g.scope != ConfigScope::Effective && g.scope != g.save_to
            });
            if mismatch {
                self.pending = Pending::SaveTo;
                return Ok(());
            }
        }
        self.save_to_confirmed = false;
        let written = self.write_all();
        // Every write through git config makes the cached levels stale.
        self.drop_config_cache();
        written
    }

    fn write_all(&mut self) -> Result<(), String> {
        if self.reg_dirty {
            self.settings.save().map_err(|e| e.to_string())?;
            self.reg_dirty = false;
        }
        self.apply_network()?;
        let pages: Vec<usize> = self.git.keys().copied().collect();
        for p in pages {
            let g = self.git[&p].clone();
            for key in &g.dirty {
                let v = g.values.get(key).cloned().flatten();
                self.cfg.store(g.save_to, key, v.as_deref()).map_err(|_| {
                    format!(
                        "Saving config failed (key: \"{key}\", value: \"{}\").",
                        v.unwrap_or_default()
                    )
                })?;
            }
            self.git.get_mut(&p).expect("page").dirty.clear();
        }
        // A saved remote is selected again, which clears its changed fields.
        if !self.remote.changed.is_empty() && self.remote.selected.is_some() {
            self.save_remote()?;
        }
        Ok(())
    }

    fn save_to_target_label(&self) -> String {
        self.git
            .values()
            .find(|g| !g.dirty.is_empty())
            .and_then(|g| match g.save_to {
                ConfigScope::Local => self.cfg.file_of(ConfigScope::Local),
                ConfigScope::Project => self.cfg.project_file(),
                other => self.cfg.file_of(other),
            })
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Runs button `action` of section `sec`.
    fn button(&mut self, sec: usize, action: Action) -> Result<(), String> {
        let open = |p: Option<PathBuf>| -> Result<(), String> {
            match p {
                Some(p) => editor::open(&p).map_err(|e| format!("{}: {e}", p.display())),
                None => Ok(()),
            }
        };
        match action {
            Action::EditLocalConfig => open(self.cfg.file_of(ConfigScope::Local)),
            Action::EditProjectConfig => open(self.cfg.project_file()),
            Action::EditGlobalConfig => open(self.cfg.file_of(ConfigScope::Global)),
            Action::EditXdgConfig => open(gitconfig::xdg_config_file()),
            Action::EditSystemConfig | Action::ViewSystemConfig => {
                open(self.cfg.file_of(ConfigScope::System))
            }
            Action::ViewEffectiveConfig => {
                let text = self.cfg.effective_listing().map_err(|e| e.to_string())?;
                let (path, mut file) =
                    koopagit_core::tempfiles::new_file("effective-config", ".txt")
                        .map_err(|e| e.to_string())?;
                std::io::Write::write_all(&mut file, text.as_bytes()).map_err(|e| e.to_string())?;
                drop(file);
                open(Some(path))
            }
            Action::ShowEnvironment => {
                let path = write_environment(&self.cfg.environment())
                    .map_err(|e| format!("Could not get environment variables:\n{e}"))?;
                open(Some(path))
            }
            Action::BugtraqTest => {
                if let Some(g) = self.git.get(&sec) {
                    self.open_tester = Some(((sec, g.scope), self.logregex(sec)));
                }
                Ok(())
            }
            Action::RemoteSave => self.save_remote(),
            Action::RemoteRename => self.rename_remote(),
            Action::RemoteRemove => {
                if let Some(n) = self
                    .remote
                    .selected
                    .and_then(|i| self.remote.list.get(i).cloned())
                {
                    self.pending = Pending::Remove(n);
                }
                Ok(())
            }
            Action::ShowActionLog => open(Some(koopagit_core::actionlog::path())),
            Action::ClearActionLog => {
                let _ = std::fs::remove_file(koopagit_core::actionlog::path());
                Ok(())
            }
            Action::RestoreDefaults => {
                let keys: Vec<&'static str> = self.pages[sec]
                    .options
                    .iter()
                    .filter_map(|o| match (&o.kind, &o.store) {
                        (Kind::Color, Store::Reg(k, _)) => Some(*k),
                        (_, Store::Reg(k, _)) if o.restorable => Some(*k),
                        _ => None,
                    })
                    .collect();
                for k in keys {
                    self.settings.remove(k);
                }
                self.reg_dirty = true;
                Ok(())
            }
            Action::BrowseFolder(key) => {
                let start = PathBuf::from(self.reg(key, ""));
                if let Some(p) =
                    crate::pick::folder("Browse", start.is_dir().then_some(start.as_path()))
                {
                    self.settings.set(key, p.to_string_lossy());
                    self.reg_dirty = true;
                }
                Ok(())
            }
            Action::BrowseFile(key) => {
                if let Some(p) = crate::pick::open_file("Browse", None, &[]) {
                    let v = p.to_string_lossy().into_owned();
                    if self.pages[sec]
                        .options
                        .iter()
                        .any(|o| o.store == Store::ProgPath(key))
                    {
                        self.prog_external.insert(key, true);
                        self.settings.set(key, join_prog(true, &v));
                    } else {
                        self.settings.set(key, v);
                    }
                    self.reg_dirty = true;
                    self.note_network_change(key);
                }
                Ok(())
            }
            Action::FirstStartWizard => {
                spawn_launcher(&Invocation::new("firststart"));
                Ok(())
            }
            Action::HookSave => self.save_hook(),
            Action::HookRemove => {
                self.remove_hook();
                Ok(())
            }
            Action::HookCopy => {
                self.copy_hook();
                Ok(())
            }
            Action::HookBrowsePath => {
                if let Some(p) = crate::pick::folder("Select folder to run script for", None) {
                    self.hook_edit.path = p.to_string_lossy().into_owned();
                }
                Ok(())
            }
            Action::HookBrowseCommand => {
                if let Some(p) = crate::pick::open_file("Select hook script file", None, &[]) {
                    self.hook_edit.command = p.to_string_lossy().into_owned();
                }
                Ok(())
            }
        }
    }
}

/// The current user can open `path` for writing ("Edit systemwide gitconfig").
fn can_write(path: &std::path::Path) -> bool {
    std::fs::OpenOptions::new().write(true).open(path).is_ok()
}

/// Upstream's sample message of the Bugtraq Regex Tester (`IDS_SAMPLEBUGTRAQTESTMSG`).
const BUGTRAQ_SAMPLE: &str = "Sample log message to test the bugtraq: regex strings.\n\nTesting mentions of issues inside a text: Mention single issue #55. Mention issues #77, #78, and #79. Mention more issues #123, #124 and #125 and some more separate ones: Issue #45, issue #46 and issue #47.\n\n\nUpdate issue #101\nFixes issue #202\nFixed issue #123\nResolves issue #88.\nCloses issue #99.\n";

/// The tester's two fields from a `bugtraq.logregex` value: the message part
/// expression and the Bug-ID expression. One line is the Bug-ID expression.
fn split_logregex(v: &str) -> (String, String) {
    let lines: Vec<&str> = v.lines().filter(|l| !l.trim().is_empty()).collect();
    match lines.as_slice() {
        [] => (String::new(), String::new()),
        [id] => (String::new(), (*id).to_owned()),
        [part, id, ..] => ((*part).to_owned(), (*id).to_owned()),
    }
}

/// The value the tester's OK stores: the message part first, then the
/// Bug-ID expression, without an empty first line.
fn join_logregex(part: &str, id: &str) -> String {
    if part.trim().is_empty() {
        id.to_owned()
    } else {
        format!("{part}\n{id}")
    }
}

/// The tester's "Found Bug-IDs:" line.
fn found_ids(part: &str, id: &str, sample: &str) -> String {
    match koopagit_core::bugtraq::BugTraq::find_ids(&join_logregex(part, id), sample) {
        Ok(ids) => ids.join(", "),
        Err(e) => e,
    }
}

/// Opens the Bugtraq Regex Tester for `value`; OK hands the two expressions
/// to `on_ok`.
fn open_tester(
    value: &str,
    on_ok: impl Fn(String, String) + 'static,
) -> Result<crate::BugtraqRegexTester, String> {
    let w = crate::BugtraqRegexTester::new().map_err(|e| e.to_string())?;
    let (part, id) = split_logregex(value);
    w.set_sample(BUGTRAQ_SAMPLE.into());
    w.set_found(found_ids(&part, &id, BUGTRAQ_SAMPLE).into());
    w.set_message_part(part.into());
    w.set_bug_id(id.into());
    let weak = w.as_weak();
    w.on_changed(move || {
        if let Some(w) = weak.upgrade() {
            w.set_found(found_ids(&w.get_message_part(), &w.get_bug_id(), &w.get_sample()).into());
        }
    });
    let weak = w.as_weak();
    w.on_ok(move || {
        if let Some(w) = weak.upgrade() {
            on_ok(w.get_message_part().into(), w.get_bug_id().into());
            let _ = w.hide();
        }
    });
    let weak = w.as_weak();
    w.on_cancel(move || {
        if let Some(w) = weak.upgrade() {
            let _ = w.hide();
        }
    });
    crate::window::show(&w, "BugtraqRegexTesterDlg").map_err(|e| e.to_string())?;
    Ok(w)
}

/// Writes `NAME=value` lines, in the given order, to a read-only temp file
/// `environment.txt` (`SetMainPage.cpp`, `OnBnClickedButtonShowEnv`).
fn write_environment(env: &[(std::ffi::OsString, std::ffi::OsString)]) -> std::io::Result<PathBuf> {
    let (path, mut file) = tempfiles::new_file("environment", ".txt")?;
    let mut text = String::new();
    for (k, v) in env {
        text.push_str(&format!(
            "{}={}\n",
            k.to_string_lossy(),
            v.to_string_lossy()
        ));
    }
    std::io::Write::write_all(&mut file, text.as_bytes())?;
    let mut perm = file.metadata()?.permissions();
    perm.set_readonly(true);
    drop(file);
    std::fs::set_permissions(&path, perm)?;
    Ok(path)
}

fn kind_code(k: &Kind) -> i32 {
    match k {
        Kind::Group => 0,
        Kind::Note => 1,
        Kind::Check => 2,
        Kind::TriState => 3,
        Kind::Text => 4,
        Kind::Multiline => 5,
        Kind::Number => 6,
        Kind::Combo { .. } => 7,
        Kind::Radio { .. } => 8,
        Kind::Button(_) => 9,
        Kind::Clear(_) => 10,
        Kind::Color => 11,
    }
}

fn tri_code(v: Option<bool>) -> i32 {
    match v {
        Some(true) => 1,
        Some(false) => 0,
        None => 2,
    }
}

/// Fills a row's value fields from a stored string.
fn fill_value(row: &mut OptRow, kind: &Kind, value: Option<&str>, git: bool) {
    let v = value.unwrap_or_default();
    match kind {
        Kind::Check => {
            row.checked = if git {
                gitconfig::parse_bool(v) == Some(true)
            } else {
                v != "0" && !v.is_empty()
            }
        }
        Kind::TriState => row.tri = tri_code(value.and_then(gitconfig::parse_bool)),
        Kind::Text | Kind::Number | Kind::Multiline => row.text = v.into(),
        Kind::Combo { values: None, .. } => row.index = v.parse().unwrap_or(0),
        Kind::Combo {
            values: Some(values),
            ..
        }
        | Kind::Radio { values, .. } => {
            row.index = values.iter().position(|x| x == v).unwrap_or(0) as i32;
        }
        _ => {}
    }
}

/// Updates `model` in place so unchanged rows (and focused editors) survive.
fn sync_model<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    if model.row_count() != rows.len() {
        model.set_vec(rows);
        return;
    }
    for (i, r) in rows.into_iter().enumerate() {
        if model.row_data(i).as_ref() != Some(&r) {
            model.set_row_data(i, r);
        }
    }
}

/// Runs the dialog. `repo` is the repository the launcher was started in, if any.
pub fn run(repo: Option<&Repo>, settings: Settings, inv: &Invocation) -> DialogResult<i32> {
    let dlg = open(repo, settings, inv)?;
    crate::window::run(&dlg, crate::window::names::SETTINGS)?;
    Ok(0)
}

/// Builds the dialog for `repo` on `/page:<page>` without running it, for tests.
#[doc(hidden)]
pub fn open_for_test(repo: Option<&Repo>, page: Option<&str>) -> DialogResult<SettingsDialog> {
    let inv = match page {
        Some(page) => Invocation::new("settings").with("page", page),
        None => Invocation::new("settings"),
    };
    open(repo, Settings::default(), &inv)
}

/// Builds the dialog and wires its callbacks to the state.
fn open(repo: Option<&Repo>, settings: Settings, inv: &Invocation) -> DialogResult<SettingsDialog> {
    let cfg = GitConfig::new(repo.map(Repo::workdir));
    let state = Rc::new(RefCell::new(State::new(
        repo,
        settings,
        cfg,
        inv.get("page"),
    )));
    let dlg = SettingsDialog::new()?;
    dlg.set_dialog_title(
        match repo {
            Some(r) => window_title(r.workdir(), "Settings"),
            None => "Settings - KoopaGit".to_owned(),
        }
        .into(),
    );
    let categories: Vec<SharedString> =
        pages::categories().iter().map(|c| c.label.into()).collect();
    dlg.set_categories(ModelRc::new(VecModel::from(categories)));
    dlg.set_file_manager(pages::FILE_MANAGER_NAME.into());
    dlg.set_context_menu_legend(pages::CONTEXT_MENU_LEGEND.into());

    let rows = Rc::new(VecModel::<OptRow>::default());
    let sections = Rc::new(VecModel::<SectionRow>::default());
    let menu_rows = Rc::new(VecModel::<MenuRow>::default());
    let advanced = Rc::new(VecModel::<KvRow>::default());
    let remotes = Rc::new(VecModel::<SharedString>::default());
    dlg.set_rows(ModelRc::from(rows.clone()));
    dlg.set_sections(ModelRc::from(sections.clone()));
    dlg.set_menu_rows(ModelRc::from(menu_rows.clone()));
    let preview_top = Rc::new(VecModel::<SharedString>::default());
    let preview_sub = Rc::new(VecModel::<SharedString>::default());
    dlg.set_preview_top(ModelRc::from(preview_top.clone()));
    dlg.set_preview_sub(ModelRc::from(preview_sub.clone()));
    dlg.set_advanced(ModelRc::from(advanced.clone()));
    dlg.set_remotes(ModelRc::from(remotes.clone()));

    // Pushes the state into the UI. `full` re-creates category-level models.
    let refresh: Rc<dyn Fn(bool)> = {
        let state = state.clone();
        let weak = dlg.as_weak();
        let (rows, sections, menu_rows, advanced, remotes) = (
            rows.clone(),
            sections.clone(),
            menu_rows.clone(),
            advanced.clone(),
            remotes.clone(),
        );
        let (preview_top, preview_sub) = (preview_top.clone(), preview_sub.clone());
        Rc::new(move |full: bool| {
            let Some(d) = weak.upgrade() else { return };
            let st = state.borrow();
            if full {
                let c = &pages::categories()[st.current];
                // The cards are re-created only for another category, so a
                // control in a card (the Remote list) keeps the focus.
                if d.get_category() == st.current as i32 {
                    sync_model(&sections, st.section_rows());
                } else {
                    sections.set_vec(st.section_rows());
                }
                d.set_category(st.current as i32);
                d.set_category_title(c.label.into());
                d.set_category_description(c.description.into());
                rows.set_vec(st.rows());
            } else {
                sync_model(&rows, st.rows());
            }
            if st.special_section(Special::ContextMenu).is_some() {
                sync_model(&menu_rows, st.menu_rows());
                let (top, sub) = st.menu_preview(d.get_preview_shift());
                let strings = |v: Vec<String>| -> Vec<SharedString> {
                    v.into_iter().map(Into::into).collect()
                };
                sync_model(&preview_top, strings(top));
                sync_model(&preview_sub, strings(sub));
            }
            if st.special_section(Special::Advanced).is_some() {
                sync_model(&advanced, st.advanced());
            }
            let hooks = st.special_section(Special::Hooks).is_some();
            d.set_show_remotes(hooks || st.special_section(Special::Remote).is_some());
            let (names, selected): (Vec<SharedString>, Option<usize>) = if hooks {
                d.set_side_caption("Hook Scripts:".into());
                (
                    st.hooks.iter().map(|h| hook_label(h).into()).collect(),
                    st.hook_selected,
                )
            } else {
                d.set_side_caption("Remote:".into());
                (
                    st.remote.list.iter().map(|r| r.as_str().into()).collect(),
                    st.remote.selected,
                )
            };
            sync_model(&remotes, names);
            d.set_remote_index(selected.map_or(-1, |i| i as i32));
            match st.git_page() {
                Some(g) => {
                    let scopes = scope_list(g.honor_project);
                    let labels: Vec<SharedString> =
                        scopes.iter().map(|s| s.label().into()).collect();
                    let enabled: Vec<bool> = scopes
                        .iter()
                        .map(|s| {
                            st.in_repo || !matches!(s, ConfigScope::Local | ConfigScope::Project)
                        })
                        .collect();
                    d.set_show_config_source(true);
                    d.set_scope_labels(ModelRc::new(VecModel::from(labels)));
                    d.set_scope_enabled(ModelRc::new(VecModel::from(enabled)));
                    d.set_scope_index(scopes.iter().position(|s| *s == g.scope).unwrap_or(0) as i32);
                    let targets = st.save_to_list(g.honor_project);
                    let labels: Vec<SharedString> =
                        targets.iter().map(|s| s.label().into()).collect();
                    d.set_save_to_labels(ModelRc::new(VecModel::from(labels)));
                    d.set_save_to_index(
                        targets.iter().position(|s| *s == g.save_to).unwrap_or(0) as i32
                    );
                }
                None => d.set_show_config_source(false),
            }
            d.set_apply_enabled(st.dirty());
            let (text, buttons, error): (String, &[&str], bool) = match &st.pending {
                Pending::None => (String::new(), &[], false),
                Pending::SaveTo => (
                    format!("Are you sure you want to save to \"{}\"?", st.save_to_target_label()),
                    &["Save", "Abort"],
                    false,
                ),
                Pending::TagOpt => (
                    "To avoid fetching wrong tags, if this is not an official remote,\nyou are advised to disable tag fetching for this remote.\nDisable tag fetching?".to_owned(),
                    &["Yes", "No"],
                    false,
                ),
                Pending::Overwrite => (
                    format!("The remote \"{}\" already exists.\nDo you want to overwrite it?", st.remote.name.trim()),
                    &["Yes", "No"],
                    false,
                ),
                Pending::Fetch(_) => (
                    "Do you want to fetch remote branches from the newly added remote?".to_owned(),
                    &["Yes", "No"],
                    false,
                ),
                Pending::Remove(n) => (
                    format!("Do you really want to remove \"{n}\"?"),
                    &["Remove", "Abort"],
                    false,
                ),
            };
            d.set_notice_check_text(
                if st.pending == Pending::TagOpt {
                    DONT_SHOW_AGAIN
                } else {
                    ""
                }
                .into(),
            );
            // A question first, then an error (shown by `report` and kept
            // until the next action), then the Remote page's notices.
            if !(text.is_empty() && d.get_notice_error()) {
                let mut warning = false;
                let text = if text.is_empty() {
                    let notice = st.remote_notice();
                    warning = notice.is_some_and(|(_, k)| k == Notice::Warning);
                    notice.map(|(t, _)| t).unwrap_or_default().to_owned()
                } else {
                    text
                };
                d.set_notice_text(text.into());
                let b: Vec<SharedString> = buttons.iter().map(|s| (*s).into()).collect();
                d.set_notice_buttons(ModelRc::new(VecModel::from(b)));
                d.set_notice_error(error);
                d.set_notice_warning(warning);
            }
        })
    };
    let report: Rc<dyn Fn(Result<(), String>)> = {
        let weak = dlg.as_weak();
        Rc::new(move |r: Result<(), String>| {
            let Some(d) = weak.upgrade() else { return };
            d.set_notice_error(false);
            d.set_notice_warning(false);
            d.set_notice_text(SharedString::new());
            if let Err(e) = r {
                d.set_notice_text(e.into());
                d.set_notice_buttons(ModelRc::default());
                d.set_notice_error(true);
            }
        })
    };
    refresh(true);
    // Opened with `/page:`: scroll to that section once its card exists.
    let _jump_timer = {
        let st = state.borrow();
        let section = st
            .sections(st.current)
            .iter()
            .position(|p| *p == st.opened)
            .unwrap_or(0) as i32;
        dlg.set_current_section(section);
        let weak = dlg.as_weak();
        let timer = slint::Timer::default();
        if section > 0 {
            timer.start(
                slint::TimerMode::SingleShot,
                std::time::Duration::from_millis(50),
                move || {
                    if let Some(d) = weak.upgrade() {
                        d.invoke_jump_to_section(section);
                    }
                },
            );
        }
        timer
    };

    macro_rules! on {
        ($setter:ident, |$st:ident $(, $arg:ident : $ty:ty)*| $body:block, $full:expr) => {{
            let state = state.clone();
            let refresh = refresh.clone();
            let report = report.clone();
            dlg.$setter(move |$($arg: $ty),*| {
                let r: Result<(), String> = {
                    let $st = &mut *state.borrow_mut();
                    $body
                };
                report(r);
                refresh($full);
            });
        }};
    }

    // Search: each change of the text lists the results; choosing one opens
    // its category, then scrolls to it once the new cards exist.
    let results = Rc::new(VecModel::<ResultRow>::default());
    dlg.set_results(ModelRc::from(results.clone()));
    {
        let (state, weak, results) = (state.clone(), dlg.as_weak(), results.clone());
        dlg.on_search_edited(move |text| {
            let Some(d) = weak.upgrade() else { return };
            let mut st = state.borrow_mut();
            results.set_vec(st.search(text.as_str()));
            d.set_result_summary(st.result_summary(text.as_str()).into());
            d.set_result_index(st.first_result());
        });
    }
    {
        let (state, weak) = (state.clone(), dlg.as_weak());
        dlg.on_result_moved(move |dir| {
            let Some(d) = weak.upgrade() else { return };
            d.set_result_index(state.borrow().step_result(d.get_result_index(), dir));
        });
    }
    {
        let (state, weak, refresh, results) = (
            state.clone(),
            dlg.as_weak(),
            refresh.clone(),
            results.clone(),
        );
        dlg.on_result_chosen(move |i| {
            let Some(d) = weak.upgrade() else { return };
            let jump = state.borrow_mut().choose(i.max(0) as usize);
            let Some(jump) = jump else { return };
            d.set_search_text("".into());
            results.set_vec(Vec::new());
            d.set_result_index(-1);
            refresh(true);
            let weak = d.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_millis(50), move || {
                if let Some(d) = weak.upgrade() {
                    d.invoke_open_result(jump.kind, jump.index, jump.focus);
                }
            });
        });
    }
    on!(
        on_category_selected,
        |st, i: i32| {
            st.show_category(i.max(0) as usize);
            Ok(())
        },
        true
    );
    on!(
        on_opt_text,
        |st, i: i32, t: SharedString| {
            st.edit_text(i as usize, t.as_str());
            Ok(())
        },
        false
    );
    on!(
        on_opt_checked,
        |st, i: i32, c: bool| {
            st.edit_checked(i as usize, c);
            Ok(())
        },
        false
    );
    on!(
        on_opt_tri,
        |st, i: i32, s: i32| {
            st.edit_tri(i as usize, s);
            Ok(())
        },
        false
    );
    on!(
        on_opt_index,
        |st, i: i32, s: i32| {
            st.edit_index(i as usize, s.max(0) as usize);
            Ok(())
        },
        false
    );
    on!(
        on_opt_inherit,
        |st, i: i32, c: bool| {
            st.edit_inherit(i as usize, c);
            Ok(())
        },
        false
    );
    on!(
        on_opt_button,
        |st, i: i32| {
            match st.opt_at(i.max(0) as usize) {
                Some((
                    sec,
                    Opt {
                        kind: Kind::Button(a),
                        ..
                    },
                )) => st.button(sec, a),
                Some((
                    _,
                    Opt {
                        kind: Kind::Clear(t),
                        ..
                    },
                )) => st.clear(t),
                _ => Ok(()),
            }
        },
        false
    );
    // The tester is opened outside the state borrow; it stays open beside the dialog.
    let tester: Rc<RefCell<Option<crate::BugtraqRegexTester>>> = Rc::default();
    let _tester_timer = {
        let (state, refresh, report, tester) = (
            state.clone(),
            refresh.clone(),
            report.clone(),
            tester.clone(),
        );
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(100),
            move || {
                let Some((target, value)) = state.borrow_mut().open_tester.take() else {
                    return;
                };
                let (st, refresh) = (state.clone(), refresh.clone());
                match open_tester(&value, move |part, id| {
                    st.borrow_mut().set_logregex(target, &part, &id);
                    refresh(true);
                }) {
                    Ok(w) => *tester.borrow_mut() = Some(w),
                    Err(e) => report(Err(e)),
                }
            },
        );
        timer
    };
    on!(
        on_menu_top_toggled,
        |st, i: i32, c: bool| {
            st.menu_toggle(i.max(0) as usize, false, c);
            Ok(())
        },
        false
    );
    on!(
        on_menu_shift_toggled,
        |st, i: i32, c: bool| {
            st.menu_toggle(i.max(0) as usize, true, c);
            Ok(())
        },
        false
    );
    // The Shift box of the preview is not saved: the refresh reads it.
    on!(on_menu_preview_shift, |_st, _shift: bool| { Ok(()) }, false);
    on!(
        on_menu_restore_default,
        |st| {
            st.menu_restore();
            Ok(())
        },
        false
    );
    on!(
        on_scope_changed,
        |st, i: i32| {
            if let Some(page) = st.config_section() {
                let scope = scope_list(st.git[&page].honor_project)[i.max(0) as usize];
                st.set_scope(page, scope);
            }
            Ok(())
        },
        true
    );
    on!(
        on_save_to_changed,
        |st, i: i32| {
            if let Some(page) = st.config_section() {
                let targets = st.save_to_list(st.git[&page].honor_project);
                if let Some(t) = targets.get(i.max(0) as usize).copied() {
                    st.git.get_mut(&page).expect("page").save_to = t;
                }
            }
            Ok(())
        },
        false
    );
    on!(
        on_remote_selected,
        |st, i: i32| {
            if st.special_section(Special::Hooks).is_some() {
                st.select_hook(Some(i.max(0) as usize));
            } else {
                st.select_remote(Some(i.max(0) as usize));
            }
            Ok(())
        },
        true
    );
    on!(
        on_advanced_edited,
        |st, i: i32, v: SharedString| { st.edit_advanced(i as usize, v.as_str()) },
        false
    );
    {
        let state = state.clone();
        let refresh = refresh.clone();
        let report = report.clone();
        let weak = dlg.as_weak();
        dlg.on_notice_clicked(move |i| {
            let remember = weak.upgrade().is_some_and(|d| {
                let checked = d.get_notice_checked();
                d.set_notice_checked(false);
                checked
            });
            let pending = std::mem::replace(&mut state.borrow_mut().pending, Pending::None);
            let r = {
                let st = &mut *state.borrow_mut();
                match (pending, i) {
                    (Pending::SaveTo, 0) => {
                        st.save_to_confirmed = true;
                        st.apply()
                    }
                    (Pending::TagOpt, a) => st.answer_tag(a == 0, remember),
                    (Pending::Overwrite, 0) => {
                        st.overwrite_confirmed = true;
                        st.save_remote()
                    }
                    (Pending::Fetch(name), 0) => {
                        if let Some(w) = st.cfg.workdir() {
                            spawn_launcher(
                                &Invocation::new("fetch")
                                    .with_paths([w.to_owned()])
                                    .with("remote", name),
                            );
                        }
                        Ok(())
                    }
                    (Pending::Remove(name), 0) => st.remove_remote(&name),
                    _ => Ok(()),
                }
            };
            report(r);
            refresh(true);
        });
    }
    {
        let state = state.clone();
        let refresh = refresh.clone();
        let report = report.clone();
        dlg.on_apply(move || {
            let r = state.borrow_mut().apply();
            report(r);
            refresh(false);
        });
    }
    {
        let state = state.clone();
        let refresh = refresh.clone();
        let report = report.clone();
        let weak = dlg.as_weak();
        dlg.on_ok(move || {
            let r = state.borrow_mut().apply();
            let ok = r.is_ok() && state.borrow().pending == Pending::None;
            report(r);
            refresh(false);
            if ok && let Some(d) = weak.upgrade() {
                let _ = d.hide();
            }
        });
    }
    {
        let weak = dlg.as_weak();
        dlg.on_cancel(move || {
            if let Some(d) = weak.upgrade() {
                let _ = d.hide();
            }
        });
    }

    Ok(dlg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use koopagit_core::git_cli::Git;

    fn state(dir: &tempfile::TempDir, in_repo: bool) -> State {
        let wt = dir.path().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        Git::new(&wt).run(["init", "-q"]).unwrap();
        let global = dir.path().join("global");
        std::fs::write(&global, "[user]\n\tname = G\n\temail = g@x\n").unwrap();
        let cfg = GitConfig::new(in_repo.then_some(wt.as_path()))
            .with_env("GIT_CONFIG_GLOBAL", &global)
            .with_env("GIT_CONFIG_NOSYSTEM", "1");
        let settings = Settings::load(&dir.path().join("settings.ini")).unwrap();
        let repo = in_repo.then(|| Repo::discover(&wt).unwrap());
        State::new(repo.as_ref(), settings, cfg, None)
    }

    /// Shows the category of the section `/page:<id>` opens.
    fn goto(st: &mut State, id: &str) {
        let i = pages::default_page(&st.pages, Some(id), st.in_repo);
        assert!(
            st.pages[i].id == id || st.pages[i].aliases.contains(&id),
            "{id}"
        );
        st.show_page(i);
    }

    /// The first row of the current category with `label`.
    fn row_index(st: &State, label: &str) -> usize {
        st.rows()
            .iter()
            .position(|r| r.label == label)
            .unwrap_or_else(|| panic!("{label}"))
    }

    fn section(st: &State, id: &str) -> usize {
        st.pages.iter().position(|p| p.id == id).unwrap()
    }

    #[test]
    fn email_from_shows_the_git_identity() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        goto(&mut st, "smtp");
        let from = &st.rows()[row_index(&st, "From")];
        assert_eq!(from.text.as_str(), "G <g@x>");
        assert!(!from.enabled);
    }

    #[test]
    fn registry_pages_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, false);
        assert_eq!(st.pages[st.opened].id, "main");
        assert_eq!(st.current, 0);
        goto(&mut st, "dialog2");
        let i = row_index(&st, "Sort tag list in reversed order");
        assert!(!st.rows()[i].checked);
        st.edit_checked(i, true);
        let i = row_index(&st, "Autoclose Git.exe dialog:");
        st.edit_index(i, 2);
        goto(&mut st, "overlay");
        let radio = st.rows().iter().position(|r| r.kind == 8).unwrap();
        assert_eq!(st.rows()[radio].index, 0);
        st.edit_index(radio, 3); // None -> CacheType 0
        let uam = row_index(&st, "Unversioned files mark parent folder as modified");
        assert!(!st.rows()[uam].enabled);
        goto(&mut st, "diff");
        st.edit_index(1, 1);
        st.edit_text(2, "meld %base %mine");
        assert!(st.dirty());
        st.apply().unwrap();
        let s = Settings::load(&dir.path().join("settings.ini")).unwrap();
        assert!(s.bool("SortTagsReversed", false));
        assert_eq!(s.dword("AutoCloseGitProgress", 0), 2);
        assert_eq!(s.dword("CacheType", 1), 0);
        assert_eq!(s.string("Diff", ""), "meld %base %mine");
    }

    #[test]
    fn context_menu_table() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, false);
        goto(&mut st, "extmenu");
        assert_eq!(
            st.pages[st.special_section(Special::ContextMenu).unwrap()].id,
            "look"
        );
        let rows = st.menu_rows();
        assert_eq!(rows.len(), settings_entries().len());
        let log = rows.iter().position(|c| c.label == "Show log").unwrap();
        let sync = rows.iter().position(|c| c.label == "Sync...").unwrap();
        let apply = rows.iter().position(|c| c.label == "Stash Apply").unwrap();
        assert!(rows[sync].top && !rows[log].top);
        assert!(rows[apply].shift && !rows[log].shift);
        assert!(!rows[log].help.is_empty());
        st.menu_toggle(log, false, true);
        st.menu_toggle(log, true, true);
        st.menu_toggle(apply, true, false);
        assert_eq!(st.menu_mask(false), bits::DEFAULT_TOP | bits::LOG);
        assert_eq!(
            st.menu_mask(true),
            (bits::DEFAULT_EXT | bits::LOG) & !bits::STASH_APPLY
        );
        st.menu_restore();
        assert_eq!(st.menu_mask(false), bits::DEFAULT_TOP);
        assert_eq!(st.menu_mask(true), bits::DEFAULT_EXT);
        st.menu_toggle(log, false, true);
        st.menu_toggle(log, true, true);
        st.apply().unwrap();
        let file = Settings::load(&dir.path().join("settings.ini")).unwrap();
        let both = |lo, hi| u64::from(file.dword(lo, 0)) | (u64::from(file.dword(hi, 0)) << 32);
        assert_eq!(
            both(keys::CONTEXT_MENU_ENTRIES, keys::CONTEXT_MENU_ENTRIES_HIGH),
            bits::DEFAULT_TOP | bits::LOG
        );
        assert_eq!(
            both(
                keys::CONTEXT_MENU_EXT_ENTRIES_LOW,
                keys::CONTEXT_MENU_EXT_ENTRIES_HIGH
            ),
            bits::DEFAULT_EXT | bits::LOG
        );
        // The second card holds the Context Menu page's other options.
        assert!(
            st.rows()
                .iter()
                .any(|r| r.label == "Hide Menus for unversioned paths")
        );
    }

    #[test]
    fn context_menu_preview_follows_the_unsaved_masks() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, false);
        goto(&mut st, "look");
        let row = |st: &State, label: &str| {
            st.menu_rows()
                .iter()
                .position(|r| r.label == label)
                .unwrap_or_else(|| panic!("{label}"))
        };
        let (top, sub) = st.menu_preview(false);
        // Commit is top level by default; Show log is in the submenu.
        assert!(top.iter().any(|l| l.starts_with("Git Commit")), "{top:?}");
        assert!(sub.iter().any(|l| l == "Show log"), "{sub:?}");
        assert!(top.iter().chain(&sub).all(|l| !l.contains('&')));
        // Separators are empty strings, never first or last in the submenu.
        assert!(sub.iter().any(String::is_empty));
        assert!(!sub.first().unwrap().is_empty() && !sub.last().unwrap().is_empty());

        // Pull needs a folder, so the sample file never shows it.
        assert!(!top.iter().chain(&sub).any(|l| l.ends_with("Pull...")));

        let log = row(&st, "Show log");
        st.menu_toggle(log, false, true);
        let (top, sub) = st.menu_preview(false);
        assert!(top.iter().any(|l| l == "Git Show log"), "{top:?}");
        assert!(!sub.iter().any(|l| l == "Show log"));

        let diff = row(&st, "Diff");
        st.menu_toggle(diff, true, true);
        let (top, sub) = st.menu_preview(false);
        assert!(!top.iter().chain(&sub).any(|l| l.ends_with("Diff")));
        let (top, sub) = st.menu_preview(true);
        assert!(sub.iter().any(|l| l == "Diff"), "{top:?} {sub:?}");

        st.menu_restore();
        let (top, sub) = st.menu_preview(false);
        assert!(!top.iter().any(|l| l == "Git Show log"));
        assert!(sub.iter().any(|l| l == "Show log") && sub.iter().any(|l| l == "Diff"));
    }

    #[test]
    fn choosing_a_search_result_opens_its_place() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        assert_eq!(st.pages[st.opened].id, "gitconfig");

        // An option: its category opens, and the jump names its row.
        let rows = st.search("gravatar url");
        assert!(rows[0].available);
        assert_eq!(rows[0].location.as_str(), "Log › Avatars");
        assert_eq!(
            st.result_summary("gravatar url "),
            "1 setting matches \u{201c}gravatar url\u{201d}."
        );
        assert_eq!(st.first_result(), 0);
        let jump = st.choose(0).unwrap();
        assert_eq!(pages::categories()[st.current].label, "Log");
        assert_eq!(jump.kind, 2);
        assert_eq!(st.rows()[jump.index as usize].label, "Gravatar URL:");
        assert!(st.hits.is_empty());

        // A section: its index in the category and its first control.
        st.search("describe");
        let i = st
            .hits
            .iter()
            .position(|h| {
                st.index[h.entry].target == search::Target::Section(section(&st, "describe"))
            })
            .unwrap();
        let jump = st.choose(i).unwrap();
        assert_eq!(jump.kind, 1);
        assert_eq!(st.section_rows()[jump.index as usize].title, "Describe");
        let first = &st.rows()[jump.focus as usize];
        assert_eq!(st.section_rows()[first.section as usize].title, "Describe");

        // The context menu and Advanced sections focus their first check box
        // and their first value.
        for (text, special, kind) in [
            ("context menu", Special::ContextMenu, 5),
            ("advanced", Special::Advanced, 6),
        ] {
            st.search(text);
            let p = st.pages.iter().position(|x| x.special == special).unwrap();
            let i = st
                .hits
                .iter()
                .position(|h| st.index[h.entry].target == search::Target::Section(p))
                .unwrap();
            let jump = st.choose(i).unwrap();
            assert_eq!(jump.kind, kind, "{text}");
            assert_eq!(st.sections(st.current)[jump.index as usize], p, "{text}");
        }

        // A context menu entry and an Advanced value.
        st.search("stash apply");
        let i = st
            .hits
            .iter()
            .position(|h| matches!(st.index[h.entry].target, search::Target::MenuEntry(_)))
            .unwrap();
        let jump = st.choose(i).unwrap();
        assert_eq!(jump.kind, 3);
        assert_eq!(st.menu_rows()[jump.index as usize].label, "Stash Apply");
        st.search("restore default");
        let i = st
            .hits
            .iter()
            .position(|h| st.index[h.entry].target == search::Target::MenuRestore)
            .unwrap();
        st.show_category(0);
        let jump = st.choose(i).unwrap();
        assert_eq!(jump.kind, 7);
        assert!(st.special_section(Special::ContextMenu).is_some());
        st.search("NumDiffWarning");
        let jump = st.choose(0).unwrap();
        assert_eq!(jump.kind, 4);
        assert_eq!(st.advanced()[jump.index as usize].key, "NumDiffWarning");

        // What KoopaGit does not have cannot be chosen, and the arrows skip it.
        let rows = st.search("credential");
        let cred = rows.iter().position(|r| !r.available).unwrap();
        assert!(st.choose(cred).is_none());
        let first = st.first_result();
        assert!(first >= 0 && st.choosable(first as usize));
        let next = st.step_result(cred as i32 - 1, 1);
        assert_ne!(next, cred as i32);
        assert!(st.search("zzzqqq").is_empty());
        assert_eq!(st.first_result(), -1);
        assert_eq!(
            st.result_summary("zzzqqq"),
            "No settings match \u{201c}zzzqqq\u{201d}."
        );
    }

    #[test]
    fn styled_results_escape_markdown_and_mark_matches() {
        let s = styled("Log *a* [b]", std::slice::from_ref(&(0..3)), true, "#000");
        assert_eq!(
            s,
            "**<font color=\"#000\"><u>Log</u></font> \\*a\\* \\[b\\]**"
        );
        assert!(slint::StyledText::from_markdown(&s).is_ok());
        let s = styled(
            "Gravatar URL:",
            std::slice::from_ref(&(4..8)),
            false,
            "#000",
        );
        assert!(slint::StyledText::from_markdown(&s).is_ok());
    }

    #[test]
    fn rows_span_the_category_and_edit_the_right_section() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, false);
        goto(&mut st, "avatars");
        let names: Vec<String> = st
            .section_rows()
            .iter()
            .map(|r| r.title.to_string())
            .collect();
        assert_eq!(
            names,
            [
                "Commit list",
                "Avatars",
                "Describe",
                "Graph colours",
                "Revision graph colours"
            ]
        );
        let rows = st.rows();
        let gravatar = row_index(&st, "Enable Gravatar");
        assert_eq!(rows[gravatar].section, 1);
        assert!(!rows[gravatar].help.is_empty());
        st.edit_checked(gravatar, true);
        let size = row_index(&st, "Abbreviated size");
        assert_eq!(rows[size].section, 2);
        st.edit_text(size, "12");
        assert!(st.settings.bool("EnableGravatar", false));
        assert_eq!(st.settings.dword("DescribeAbbreviatedSize", 7), 12);
        // Switching the category keeps unsaved edits.
        goto(&mut st, "main");
        goto(&mut st, "dialog");
        assert!(st.rows()[gravatar].checked);
        assert!(st.dirty());
    }

    #[test]
    fn git_page_scopes_inherit_and_save() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        let page = st.config_section().unwrap();
        assert_eq!(st.pages[page].id, "gitconfig");
        let g = &st.git[&page];
        assert_eq!(g.scope, ConfigScope::Effective);
        let name = row_index(&st, "Name:");
        let rows = st.rows();
        assert_eq!(rows[name].text.as_str(), "G");
        assert!(!rows[name].enabled, "Effective is read-only");
        let quote = row_index(&st, "QuotePath");
        assert_eq!(rows[quote].tri, 1, "unset quotepath shows git's default");

        st.set_scope(page, ConfigScope::Local);
        assert!(st.rows()[name].inherited);
        st.edit_inherit(name, false);
        st.edit_text(name, "Local Me");
        let crlf = row_index(&st, "AutoCrLf:");
        st.edit_index(crlf, 3);
        st.apply().unwrap();
        assert_eq!(
            st.cfg
                .get(ConfigScope::Local, "user.name", false)
                .as_deref(),
            Some("Local Me")
        );
        assert_eq!(
            st.cfg
                .get(ConfigScope::Local, "core.autocrlf", false)
                .as_deref(),
            Some("input")
        );
        st.edit_inherit(name, true);
        st.apply().unwrap();
        assert_eq!(st.cfg.get(ConfigScope::Local, "user.name", false), None);

        // Saving to another level than the one viewed asks first.
        st.git.get_mut(&page).unwrap().save_to = ConfigScope::Global;
        st.edit_text(name, "x");
        st.apply().unwrap();
        assert_eq!(st.pending, Pending::SaveTo);
    }

    #[test]
    fn pages_fill_on_first_show() {
        let dir = tempfile::tempdir().unwrap();
        let wt = dir.path().join("wt");
        std::fs::create_dir_all(&wt).unwrap();
        Git::new(&wt).run(["init", "-q"]).unwrap();
        let global = dir.path().join("global");
        std::fs::write(&global, "[core]\n\tautocrlf = input\n").unwrap();
        let cfg = GitConfig::new(Some(&wt))
            .with_env("GIT_CONFIG_GLOBAL", &global)
            .with_env("GIT_CONFIG_NOSYSTEM", "1");
        cfg.set(ConfigScope::Local, "core.sshCommand", "ssh -v")
            .unwrap();
        cfg.set(ConfigScope::Project, "tgit.logminsize", "7")
            .unwrap();
        let settings = Settings::load(&dir.path().join("settings.ini")).unwrap();
        let repo = Repo::discover(&wt).unwrap();
        let mut st = State::new(Some(&repo), settings, cfg.clone(), Some("main"));
        assert_eq!(st.pages[st.opened].id, "main");
        assert!(st.git.values().all(|g| !g.filled));
        assert!(
            st.config.is_empty(),
            "no config read for a page without git options"
        );
        assert!(st.remote.list.is_empty() && !st.remotes_loaded);

        // The remote list is read when the Git category first shows.
        cfg.run_git(&gitconfig::remote_add("origin", "/srv/x"))
            .unwrap();
        // No identity: the Git page starts on the Global level.
        goto(&mut st, "gitconfig");
        let g = &st.git[&section(&st, "gitconfig")];
        assert!(g.filled);
        assert_eq!(g.scope, ConfigScope::Global);
        for page in 0..st.pages.len() {
            if !st.git.contains_key(&page) {
                continue;
            }
            st.show_page(page);
            for scope in scope_list(st.git[&page].honor_project) {
                st.set_scope(page, scope);
                let g = &st.git[&page];
                for (key, v) in &g.values {
                    assert_eq!(
                        *v,
                        cfg.get(scope, key, g.honor_project),
                        "{} {scope:?} {key}",
                        st.pages[page].id
                    );
                }
            }
        }

        goto(&mut st, "gitremote");
        assert_eq!(st.remote.list, ["origin"]);
        st.select_remote(Some(0));
        assert_eq!(st.remote.url, "/srv/x");
    }

    #[test]
    fn effective_click_reads_the_project_file_again() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        let page = st
            .pages
            .iter()
            .position(|p| p.config_source == Some(true))
            .unwrap();
        st.show_page(page);
        let key = st.pages[page]
            .options
            .iter()
            .find_map(|o| match o.store {
                Store::Git(k) => Some(k),
                _ => None,
            })
            .unwrap();
        st.set_scope(page, ConfigScope::Effective);
        assert!(st.config.contains_key(&ConfigScope::Project));
        st.cfg.set(ConfigScope::Project, key, "7").unwrap();
        st.set_scope(page, ConfigScope::Effective);
        assert_eq!(
            st.git[&page].values.get(key).cloned().flatten().as_deref(),
            Some("7")
        );
    }

    #[test]
    fn writes_drop_the_config_cache() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        assert!(!st.config.is_empty());
        let page = st.config_section().unwrap();
        st.set_scope(page, ConfigScope::Local);
        let name = row_index(&st, "Name:");
        st.edit_inherit(name, false);
        st.edit_text(name, "L");
        st.apply().unwrap();
        assert!(st.config.is_empty());
        st.set_scope(page, ConfigScope::Effective);
        assert_eq!(st.rows()[name].text.as_str(), "L");
    }

    #[test]
    fn remote_page_add_rename_remove() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        goto(&mut st, "gitremote");
        let url = row_index(&st, "URL:");
        st.edit_text(url, r"C:\srv\repo.git");
        assert_eq!(st.remote.name, "origin");
        st.save_remote().unwrap();
        assert_eq!(st.pending, Pending::Fetch("origin".into()));
        st.pending = Pending::None;
        assert_eq!(st.remote.list, ["origin"]);
        assert_eq!(st.remote.url, "C:/srv/repo.git");

        // A second remote asks about tag fetching.
        st.select_remote(None);
        st.remote.name = "fork".into();
        st.remote.url = "/x".into();
        st.save_remote().unwrap();
        assert_eq!(st.pending, Pending::TagOpt);
        st.tag_answer = Some(true);
        st.save_remote().unwrap();
        assert_eq!(
            st.cfg
                .get(ConfigScope::Local, "remote.fork.tagopt", false)
                .as_deref(),
            Some("--no-tags")
        );

        st.remote.name = "mine".into();
        st.rename_remote().unwrap();
        assert_eq!(st.remote.list, ["mine", "origin"]);
        st.remove_remote("mine").unwrap();
        assert_eq!(st.remote.list, ["origin"]);
    }

    #[test]
    fn remote_save_writes_only_changed_fields() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        st.cfg
            .run_git(&gitconfig::remote_add("origin", "/srv/a"))
            .unwrap();
        goto(&mut st, "gitremote");
        st.reload_remotes(None);
        st.select_remote(Some(0));
        // Another writer changes the remote behind the dialog's back.
        st.cfg
            .set(ConfigScope::Local, "remote.origin.url", "/srv/b")
            .unwrap();
        st.cfg
            .set(ConfigScope::Local, "remote.origin.prune", "true")
            .unwrap();
        st.edit_text(row_index(&st, "Push URL:"), "/srv/push");
        assert_eq!(st.remote.changed, HashSet::from([RemoteField::PushUrl]));
        st.save_remote().unwrap();
        let get = |k| st.cfg.get(ConfigScope::Local, k, false);
        assert_eq!(get("remote.origin.pushurl").as_deref(), Some("/srv/push"));
        assert_eq!(get("remote.origin.url").as_deref(), Some("/srv/b"));
        assert_eq!(get("remote.origin.prune").as_deref(), Some("true"));
        assert!(st.remote.changed.is_empty(), "selecting clears the set");
    }

    #[test]
    fn remote_page_hint_and_collision() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        goto(&mut st, "gitremote");
        assert_eq!(st.remote_notice(), Some((REMOTE_HINT, Notice::Info)));
        let name = row_index(&st, "Remote:");
        st.edit_text(name, "o");
        assert_eq!(st.remote_notice(), None, "the first edit hides the hint");

        st.cfg
            .run_git(&gitconfig::remote_add("origin", "/srv/a"))
            .unwrap();
        st.cfg
            .run_git(&[
                "config".to_owned(),
                "--add".to_owned(),
                "remote.origin.fetch".to_owned(),
                "+refs/heads/x:refs/remotes/taken".to_owned(),
            ])
            .unwrap();
        st.reload_remotes(None);
        goto(&mut st, "gitconfig");
        goto(&mut st, "gitremote");
        assert_eq!(st.remote_notice(), None, "no hint with remotes");
        st.edit_text(name, "taken");
        assert_eq!(st.remote_notice(), Some((REMOTE_COLLIDES, Notice::Warning)));
        st.edit_text(name, "taken2");
        assert_eq!(st.remote_notice(), None);
        st.select_remote(Some(0));
        assert_eq!(st.remote_notice(), None, "its own fetch does not collide");
    }

    #[test]
    fn stored_tag_answer_skips_the_question() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        st.cfg
            .run_git(&gitconfig::remote_add("origin", "/srv/a"))
            .unwrap();
        goto(&mut st, "gitremote");
        st.reload_remotes(None);
        st.remote.name = "fork".into();
        st.remote.url = "/x".into();
        st.settings.set(TAG_OPT_DECISION, 6);
        st.save_remote().unwrap();
        assert_eq!(st.pending, Pending::Fetch("fork".into()));
        assert_eq!(
            st.cfg
                .get(ConfigScope::Local, "remote.fork.tagopt", false)
                .as_deref(),
            Some("--no-tags")
        );

        // "Don't show this message again" stores the answer at once.
        st.settings.remove(TAG_OPT_DECISION);
        st.select_remote(None);
        st.remote.name = "third".into();
        st.remote.url = "/y".into();
        st.save_remote().unwrap();
        assert_eq!(st.pending, Pending::TagOpt);
        st.pending = Pending::None;
        st.answer_tag(false, true).unwrap();
        let file = Settings::load(&dir.path().join("settings.ini")).unwrap();
        assert_eq!(file.dword(TAG_OPT_DECISION, 0), 7);
        assert_eq!(
            st.cfg.get(ConfigScope::Local, "remote.third.tagopt", false),
            None
        );
    }

    #[test]
    fn advanced_lists_the_values_koopagit_reads() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, false);
        goto(&mut st, "advanced");
        let rows = st.advanced();
        let names: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(
            names,
            [
                "FetchVerbose",
                "LogIncludeWorkingTreeChanges",
                "NamedRemoteFetchAll",
                "NumDiffWarning",
                "ShellMenuAccelerators",
                "ShortHashLengthForHyperLinkInLogMessage"
            ]
        );
        assert!(rows.iter().all(|r| !r.help.is_empty()));
        let at = |name: &str| names.iter().position(|n| *n == name).unwrap();
        let row = |st: &State, name: &str| st.advanced()[at(name)].clone();
        // Never stored: the default shows.
        assert_eq!(row(&st, "NamedRemoteFetchAll").value.as_str(), "true");
        assert_eq!(row(&st, "NumDiffWarning").value.as_str(), "10");

        // A value equal to the current one is not stored.
        st.edit_advanced(at("FetchVerbose"), "true").unwrap();
        assert_eq!(st.settings.get("FetchVerbose"), None);
        assert!(!st.dirty());
        st.edit_advanced(at("FetchVerbose"), "false").unwrap();
        assert_eq!(st.settings.get("FetchVerbose"), Some("0"));
        st.edit_advanced(at("FetchVerbose"), "true").unwrap();
        assert_eq!(st.settings.get("FetchVerbose"), Some("1"));
        st.edit_advanced(at("NumDiffWarning"), "25").unwrap();
        assert_eq!(
            st.edit_advanced(at("NumDiffWarning"), "abc"),
            Err("Invalid value for NumDiffWarning.".to_owned())
        );
        assert_eq!(
            st.edit_advanced(at("FetchVerbose"), "yes"),
            Err("Invalid value for FetchVerbose.".to_owned())
        );
        assert_eq!(row(&st, "NumDiffWarning").value.as_str(), "25");
        st.apply().unwrap();
        let file = Settings::load(&dir.path().join("settings.ini")).unwrap();
        assert_eq!(file.dword("NumDiffWarning", 10), 25);
        assert!(file.bool("FetchVerbose", false));

        // An empty text removes the value, so the default applies.
        st.edit_advanced(at("NumDiffWarning"), "").unwrap();
        st.apply().unwrap();
        let file = Settings::load(&dir.path().join("settings.ini")).unwrap();
        assert_eq!(file.get("NumDiffWarning"), None);
        assert_eq!(row(&st, "NumDiffWarning").value.as_str(), "10");
    }

    #[test]
    fn environment_file_is_sorted_and_read_only() {
        let dir = tempfile::tempdir().unwrap();
        let st = state(&dir, false);
        let env = st.cfg.environment();
        assert!(env.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(
            env.iter()
                .any(|(k, v)| k == "GIT_CONFIG_NOSYSTEM" && v == "1")
        );
        let path = write_environment(&env).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("GIT_TERMINAL_PROMPT=0\n"));
        assert!(std::fs::metadata(&path).unwrap().permissions().readonly());
        let mut p = std::fs::metadata(&path).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&path, p).unwrap();
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn logregex_test_button_and_fields() {
        assert_eq!(split_logregex("a\nb"), ("a".into(), "b".into()));
        assert_eq!(split_logregex("b"), (String::new(), "b".into()));
        assert_eq!(join_logregex("", "b"), "b");
        assert_eq!(join_logregex("a", "b"), "a\nb");
        assert_eq!(found_ids("", "#(\\d+)", "x #1 #22"), "1, 22");
        assert!(!found_ids("", "(", "x").is_empty());
        assert_eq!(
            found_ids("[Ii]ssues? #\\d+", "(\\d+)", BUGTRAQ_SAMPLE),
            "55, 77, 123, 45, 46, 47, 101, 202, 123, 88, 99"
        );

        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        goto(&mut st, "bugtraqconfig");
        let test = row_index(&st, "Test");
        assert!(!st.rows()[test].enabled, "Effective is read-only");
        let page = st.config_section().unwrap();
        assert_eq!(st.pages[page].id, "bugtraqconfig");
        st.set_scope(page, ConfigScope::Local);
        assert!(!st.rows()[test].enabled, "logregex inherits");
        let re = row_index(&st, "bugtraq.logregex");
        st.edit_inherit(re, false);
        assert!(st.rows()[test].enabled);
        st.button(page, Action::BugtraqTest).unwrap();
        let (target, value) = st.open_tester.take().unwrap();
        assert_eq!((target, value.as_str()), ((page, ConfigScope::Local), ""));
        // OK lands on the page and level Test was clicked on, not on the one shown.
        goto(&mut st, "gitconfig");
        st.set_logregex(target, "part", "#(\\d+)");
        assert!(
            st.git_page()
                .is_none_or(|g| !g.dirty.contains("bugtraq.logregex"))
        );
        st.show_page(page);
        st.apply().unwrap();
        assert_eq!(
            st.cfg
                .get(ConfigScope::Local, "bugtraq.logregex", false)
                .as_deref(),
            Some("part\n#(\\d+)")
        );
        // The level changed since Test: OK no longer has a field to write into.
        st.set_scope(page, ConfigScope::Global);
        st.set_logregex(target, "other", "x");
        assert!(!st.git[&page].dirty.contains("bugtraq.logregex"));
    }

    #[test]
    fn saved_data_counts_and_clear() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, false);
        st.settings.push_history(r"History\PushURLS", "url", "a", 5);
        st.settings
            .push_history(r"History\commitX", "logmsgs", "m", 5);
        st.settings.set("PushAllBranches", 1);
        assert_eq!(st.clear_count(ClearTarget::UrlHistory), 1);
        assert_eq!(st.clear_count(ClearTarget::LogMessages), 1);
        assert_eq!(st.clear_count(ClearTarget::StoredDecisions), 1);
        st.clear(ClearTarget::UrlHistory).unwrap();
        st.clear(ClearTarget::StoredDecisions).unwrap();
        assert_eq!(st.clear_count(ClearTarget::UrlHistory), 0);
        assert_eq!(st.clear_count(ClearTarget::StoredDecisions), 0);
        assert_eq!(st.clear_count(ClearTarget::LogMessages), 1);
    }

    #[test]
    fn unavailable_options_are_not_shown() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, true);
        for c in 0..pages::categories().len() {
            st.show_category(c);
            for (p, o) in st.row_map() {
                assert!(!st.pages[p].options[o].unavailable, "{}", st.pages[p].id);
            }
        }
        goto(&mut st, "commitdlg");
        let labels: Vec<String> = st.rows().iter().map(|r| r.label.to_string()).collect();
        for hidden in [
            "Use auto-completion of file paths and keywords",
            "Timeout in seconds to stop the auto-completion parsing",
            "Language:",
            "Overlay Icon:",
        ] {
            assert!(!labels.contains(&hidden.to_owned()), "{hidden}");
        }
        assert!(labels.contains(&"Select items automatically".to_owned()));
        goto(&mut st, "dialog2");
        let labels: Vec<String> = st.rows().iter().map(|r| r.label.to_string()).collect();
        assert!(!labels.contains(&"Disable sounds".to_owned()));
        assert!(labels.contains(&"Randomize Sync Dialog startup position".to_owned()));
        goto(&mut st, "save");
        assert_eq!(
            st.rows().iter().any(|r| r.label == "Authentication data"),
            cfg!(windows)
        );
        let log_cache = &st.rows()[row_index(&st, "Log messages (Show log dialog)")];
        assert!(!log_cache.enabled);
        assert_eq!(log_cache.text.as_str(), "0");
    }

    #[test]
    fn restore_default_resets_its_own_section() {
        let dir = tempfile::tempdir().unwrap();
        let mut st = state(&dir, false);
        goto(&mut st, "color1");
        st.edit_checked(row_index(&st, "Dark theme"), true);
        st.edit_text(row_index(&st, "added files"), "#123456");
        goto(&mut st, "revgraph");
        let local = row_index(&st, "Use local branch color for current branch");
        st.edit_checked(local, true);
        st.edit_text(row_index(&st, "Note node"), "#123456");
        let width = row_index(&st, "Line width");
        let node = row_index(&st, "Node size");
        st.edit_text(width, "5");
        st.edit_text(node, "3");
        st.edit_text(row_index(&st, "Tag"), "#654321");
        st.edit_text(row_index(&st, "LINE2"), "#654321");

        // Graph colours: Colors 2 and Colors 3 together.
        st.button(section(&st, "color2"), Action::RestoreDefaults)
            .unwrap();
        assert_eq!(st.settings.get(r"Colors\Tag"), None);
        assert_eq!(st.settings.get(r"Colors\BranchLine2"), None);
        assert_eq!(st.rows()[width].text.as_str(), "2");
        assert_eq!(st.rows()[node].text.as_str(), "10");
        assert!(st.settings.get(r"Colors\NoteNode").is_some());
        assert!(st.settings.get(r"Colors\Added").is_some());

        // Revision graph colours: its colours and its option.
        st.button(section(&st, "revgraph"), Action::RestoreDefaults)
            .unwrap();
        assert_eq!(st.settings.get(r"Colors\NoteNode"), None);
        assert!(!st.rows()[local].checked);
        assert!(st.settings.get(r"Colors\Added").is_some());

        // File status colours: not "Dark theme".
        st.button(section(&st, "color1"), Action::RestoreDefaults)
            .unwrap();
        assert_eq!(st.settings.get(r"Colors\Added"), None);
        assert!(st.settings.bool("DarkTheme", false), "Dark theme stays");
        st.apply().unwrap();
        let file = Settings::load(&dir.path().join("settings.ini")).unwrap();
        assert_eq!(file.get(r"TortoiseProc\Graph\LogLineWidth"), None);
        assert!(file.bool("DarkTheme", false));
    }

    #[test]
    fn edit_system_config_needs_a_writable_file() {
        let dir = tempfile::tempdir().unwrap();
        // `git config --system` ignores GIT_CONFIG_NOSYSTEM, so point it at a
        // missing file: CI machines (Windows) can have a writable one.
        let _ = state(&dir, false);
        let cfg = GitConfig::new(None)
            .with_env("GIT_CONFIG_GLOBAL", dir.path().join("global"))
            .with_env("GIT_CONFIG_SYSTEM", dir.path().join("missing"));
        let settings = Settings::load(&dir.path().join("settings.ini")).unwrap();
        let st = State::new(None, settings, cfg, None);
        let row = |st: &State| {
            let i = st.pages.iter().position(|p| p.id == "gitconfig").unwrap();
            let edit = st.pages[i]
                .options
                .iter()
                .position(|o| o.kind == Kind::Button(Action::EditSystemConfig))
                .unwrap();
            let view = st.pages[i]
                .options
                .iter()
                .position(|o| o.kind == Kind::Button(Action::ViewSystemConfig))
                .unwrap();
            assert_eq!(edit + 1, view, "Edit comes before View");
            assert_eq!(st.pages[i].options[edit].label, "Edit systemwide gitconfig");
            st.row(&st.pages[i].options[edit], None, false, true)
                .enabled
        };
        assert!(!row(&st), "no system config file");

        let system = dir.path().join("system");
        std::fs::write(&system, "[core]\n\tx = 1\n").unwrap();
        let cfg = GitConfig::new(None)
            .with_env("GIT_CONFIG_GLOBAL", dir.path().join("global"))
            .with_env("GIT_CONFIG_SYSTEM", &system);
        let settings = Settings::load(&dir.path().join("settings.ini")).unwrap();
        let st = State::new(None, settings, cfg, None);
        assert!(row(&st));
        assert!(!can_write(&dir.path().join("missing")));
    }

    #[test]
    fn clear_does_not_save_other_edits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.ini");
        let mut st = state(&dir, false);
        st.settings.push_history(r"History\PushURLS", "url", "a", 5);
        st.settings.save().unwrap();
        goto(&mut st, "dialog2");
        let i = row_index(&st, "Sort tag list in reversed order");
        st.edit_checked(i, true);
        st.clear(ClearTarget::UrlHistory).unwrap();
        let file = Settings::load(&path).unwrap();
        assert!(file.history(r"History\PushURLS", "url").is_empty());
        assert_eq!(file.get("SortTagsReversed"), None);
        assert!(st.dirty());
        st.apply().unwrap();
        assert!(
            Settings::load(&path)
                .unwrap()
                .bool("SortTagsReversed", false)
        );
    }
}
