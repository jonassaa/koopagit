//! Settings page definitions: tree order, labels, storage keys and defaults
//! (`CSettings::AddPropPages` and the individual property pages).

/// Where an option's value lives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Store {
    /// Display only.
    None,
    /// Display only: the git identity mails are sent from (Email page "From").
    Sender,
    /// TortoiseGit registry value (KoopaGit settings file): key and default.
    /// Booleans are `0`/`1`; combos without explicit values store the index.
    Reg(&'static str, &'static str),
    /// A git config key, read/written at the page's config scope.
    Git(&'static str),
    /// The built-in/external radio of a program setting (`#` rule).
    ProgMode(&'static str),
    /// The path of a program setting (`#` rule).
    ProgPath(&'static str),
    /// One half of `MergeBlockTrustBehavior`: `false` = block, `true` = trust.
    BlockTrust(bool),
    /// A field of the remote edited on the Remote page.
    Remote(RemoteField),
    /// A field of the hook edited on the Hook Scripts page.
    Hook(HookField),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookField {
    Enabled,
    Type,
    /// "Run for this repository": the path becomes the current work tree.
    ThisRepository,
    Path,
    Command,
    Wait,
    Hide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RemoteField {
    Name,
    Url,
    PushUrl,
    PuttyKey,
    Tags,
    PushDefault,
    Prune,
}

/// Button actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    EditLocalConfig,
    EditProjectConfig,
    ViewEffectiveConfig,
    EditGlobalConfig,
    EditXdgConfig,
    /// "Edit systemwide gitconfig": enabled only when the file is writable.
    EditSystemConfig,
    ViewSystemConfig,
    /// "Show Environment Variables" (General).
    ShowEnvironment,
    /// "Test" beside `bugtraq.logregex`: the Bugtraq Regex Tester.
    BugtraqTest,
    RemoteSave,
    RemoteRemove,
    RemoteRename,
    ShowActionLog,
    ClearActionLog,
    /// "Restore Default": removes the page's stored registry values.
    RestoreDefaults,
    /// "..." / "Browse...": pick a folder for the registry value.
    BrowseFolder(&'static str),
    /// "..." / "Browse...": pick a file for the registry value.
    BrowseFile(&'static str),
    HookSave,
    HookRemove,
    HookCopy,
    HookBrowsePath,
    HookBrowseCommand,
    /// "Re-run First Start Wizard".
    FirstStartWizard,
}

/// Saved Data rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearTarget {
    UrlHistory,
    LogMessages,
    LogCache,
    DialogSizes,
    Authentication,
    TempFiles,
    StoredDecisions,
}

impl ClearTarget {
    pub fn label(self) -> &'static str {
        match self {
            ClearTarget::UrlHistory => "URL history",
            ClearTarget::LogMessages => "Log messages (Input dialog)",
            ClearTarget::LogCache => "Log messages (Show log dialog)",
            ClearTarget::DialogSizes => "Dialog sizes and positions",
            ClearTarget::Authentication => "Authentication data",
            ClearTarget::TempFiles => "Temp files (including Gravatar images)",
            ClearTarget::StoredDecisions => "Stored decisions",
        }
    }

    /// The explanation under the row.
    pub fn help(self) -> &'static str {
        match self {
            ClearTarget::UrlHistory => {
                "The addresses you typed in Clone, Pull, Push and other dialogs, which they offer again."
            }
            ClearTarget::LogMessages => {
                "Your earlier commit messages, which the Commit dialog offers again."
            }
            ClearTarget::LogCache => {
                "TortoiseGit's cache of the Log's commits. KoopaGit keeps no log cache, so there is nothing to clear."
            }
            ClearTarget::DialogSizes => {
                "The sizes and places of the dialogs. Cleared, each dialog opens at its default size."
            }
            ClearTarget::Authentication => {
                "The passwords git keeps in the Windows credential store for git:* addresses."
            }
            ClearTarget::TempFiles => {
                "Files KoopaGit made for diffs and other views, and the Gravatar pictures. Files of KoopaGit windows still open are kept."
            }
            ClearTarget::StoredDecisions => {
                "Your answers to questions with \"Don't show this message again\". Cleared, the questions show again."
            }
        }
    }
}

/// History keys removed by "URL history: Clear" (`SetSavedDataPage.cpp:200-210`).
pub const URL_HISTORY_KEYS: &[&str] = &[
    r"History\repoURLS",
    r"History\FormatPatchURLS",
    r"History\PullURLS",
    r"History\PushURLS",
    r"History\SubModuleRepoURLS",
    r"History\SyncURL",
];

/// "Do not show again" decisions removed by "Stored decisions: Clear".
pub const STORED_DECISIONS: &[&str] = &[
    "OldMsysgitVersionWarning",
    "OpenRebaseRemoteBranchEqualsHEAD",
    "OpenRebaseRemoteBranchUnchanged",
    "OpenRebaseRemoteBranchFastForwards",
    "DaemonNoSecurityWarning",
    "NothingToCommitShowUnversioned",
    "NoJumpNotFoundWarning",
    "HintHierarchicalConfig",
    "HintStagingMode",
    "TagOptNoTagsWarning",
    "NoStashIncludeUntrackedWarning",
    "CommitMergeHint",
    "AskSetTrackedBranch",
    "StashPopShowChanges",
    "StashPopShowConflictChanges",
    "CommitWarnOnUnresolved",
    "CommitAskBeforeCancel",
    "PushAllBranches",
    "CommitMessageContainsConflictHint",
    "MergeConflictsNeedsCommit",
    "CommitMessageTemplateNotEdited",
    r"TortoiseGitMerge\DeleteFileWhenEmpty",
    "approvedhooks",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Group,
    Note,
    Check,
    TriState,
    Text,
    Multiline,
    Number,
    /// `values: None` stores the selected index.
    Combo {
        labels: Vec<String>,
        values: Option<Vec<String>>,
    },
    Radio {
        labels: Vec<String>,
        values: Vec<String>,
    },
    Button(Action),
    Clear(ClearTarget),
    /// A colour stored as a Windows `COLORREF` DWORD (`0x00BBGGRR`), edited as `#RRGGBB`.
    Color,
}

/// One row of a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opt {
    pub label: String,
    pub kind: Kind,
    pub store: Store,
    /// Show the "inherit" checkbox (git config sections).
    pub inherit: bool,
    /// Only enabled while the repository is available.
    pub needs_repo: bool,
    /// KoopaGit does not read it: the section does not show it, and search
    /// lists it as "Not available in KoopaGit" (docs/divergences.md).
    pub unavailable: bool,
    /// "Restore Default" of the section removes it too.
    pub restorable: bool,
    /// The explanation under the label: one or two sentences, at most 200
    /// characters.
    pub help: &'static str,
}

/// The label suffix of an option KoopaGit does not read.
pub const UNAVAILABLE: &str = " (not available in KoopaGit)";

impl Opt {
    fn new(label: &str, kind: Kind, store: Store) -> Self {
        Opt {
            label: label.to_owned(),
            kind,
            store,
            inherit: false,
            needs_repo: false,
            unavailable: false,
            restorable: false,
            help: "",
        }
    }

    fn inherit(mut self) -> Self {
        self.inherit = true;
        self
    }

    fn needs_repo(mut self) -> Self {
        self.needs_repo = true;
        self
    }

    fn unavailable(mut self) -> Self {
        self.unavailable = true;
        self
    }

    fn restorable(mut self) -> Self {
        self.restorable = true;
        self
    }

    fn help(mut self, text: &'static str) -> Self {
        self.help = text;
        self
    }

    /// The option has a value or an action a person can change or start.
    pub fn settable(&self) -> bool {
        match &self.kind {
            Kind::Group | Kind::Note => false,
            Kind::Button(a) => !matches!(
                a,
                Action::BrowseFolder(_)
                    | Action::BrowseFile(_)
                    | Action::RemoteSave
                    | Action::RemoteRemove
                    | Action::RemoteRename
                    | Action::HookSave
                    | Action::HookRemove
                    | Action::HookCopy
                    | Action::HookBrowsePath
                    | Action::HookBrowseCommand
            ),
            _ => !matches!(
                self.store,
                Store::Remote(_) | Store::Hook(_) | Store::Sender
            ),
        }
    }
}

fn group(label: &str) -> Opt {
    Opt::new(label, Kind::Group, Store::None)
}
fn note(label: &str) -> Opt {
    Opt::new(label, Kind::Note, Store::None)
}
fn check(label: &str, key: &'static str, default: bool) -> Opt {
    Opt::new(
        label,
        Kind::Check,
        Store::Reg(key, if default { "1" } else { "0" }),
    )
}
fn text(label: &str, key: &'static str, default: &'static str) -> Opt {
    Opt::new(label, Kind::Text, Store::Reg(key, default))
}
fn number(label: &str, key: &'static str, default: &'static str) -> Opt {
    Opt::new(label, Kind::Number, Store::Reg(key, default))
}
fn multiline(label: &str, key: &'static str) -> Opt {
    Opt::new(label, Kind::Multiline, Store::Reg(key, ""))
}
fn combo_index(label: &str, key: &'static str, default: &'static str, items: &[&str]) -> Opt {
    Opt::new(
        label,
        Kind::Combo {
            labels: strings(items),
            values: None,
        },
        Store::Reg(key, default),
    )
}
fn git_text(label: &str, key: &'static str) -> Opt {
    Opt::new(label, Kind::Text, Store::Git(key)).inherit()
}
fn git_combo(label: &str, key: &'static str, labels: &[&str], values: &[&str]) -> Opt {
    Opt::new(
        label,
        Kind::Combo {
            labels: strings(labels),
            values: Some(strings(values)),
        },
        Store::Git(key),
    )
}
fn button(label: &str, action: Action) -> Opt {
    Opt::new(label, Kind::Button(action), Store::None)
}
/// A program setting: its group, the built-in/external radio and the path.
/// The radio and the path have no label of their own and take `help`.
fn prog(group_label: &str, key: &'static str, builtin: &str, help: &'static str) -> Vec<Opt> {
    vec![
        group(group_label),
        Opt::new(
            "",
            Kind::Radio {
                labels: strings(&[builtin, "External"]),
                values: strings(&["0", "1"]),
            },
            Store::ProgMode(key),
        )
        .help(help),
        Opt::new("", Kind::Text, Store::ProgPath(key)).help(help),
    ]
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

/// Section-specific behaviour beyond a list of options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Special {
    None,
    /// The context menu table (both masks) and its preview.
    ContextMenu,
    /// Remote list on the left of the options.
    Remote,
    /// Upstream's fixed list of hidden values ([`ADVANCED`]).
    Advanced,
    /// Hook script list on the left of the options.
    Hooks,
}

/// A category of the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Category {
    pub id: &'static str,
    pub label: &'static str,
    /// The line under the category's name.
    pub description: &'static str,
}

const fn category(id: &'static str, label: &'static str, description: &'static str) -> Category {
    Category {
        id,
        label,
        description,
    }
}

/// The eleven categories, in sidebar order.
const CATEGORIES: &[Category] = &[
    category(
        "general",
        "General",
        "KoopaGit's language and look, and the programs it uses.",
    ),
    category(
        "filemanager",
        "File manager",
        "KoopaGit's entries in the right-click menu, and the status icons on files and folders.",
    ),
    category(
        "log",
        "Log",
        "How the Log window and the revision graph show commits.",
    ),
    category(
        "commit",
        "Commit",
        "The Commit dialog, and the rules a project sets for commit messages.",
    ),
    category(
        "diff",
        "Diff, merge and blame",
        "The programs and viewers that show changes, resolve conflicts and show who changed each line.",
    ),
    category(
        "git",
        "Git",
        "Your git identity and other git config values, and this repository's remotes.",
    ),
    category(
        "hooks",
        "Hooks and issue trackers",
        "Scripts KoopaGit runs at certain steps, and links from commit messages to an issue tracker.",
    ),
    category(
        "network",
        "Network and email",
        "How KoopaGit reaches remote servers, and how it sends patches by email.",
    ),
    category(
        "dialogs",
        "Dialogs",
        "Behaviour shared by the progress dialog and other dialogs.",
    ),
    category(
        "saved",
        "Saved data",
        "Data KoopaGit keeps between sessions, and how to clear it.",
    ),
    category("advanced", "Advanced", "Hidden values for special cases."),
];

pub fn categories() -> &'static [Category] {
    CATEGORIES
}

const GENERAL: usize = 0;
const FILE_MANAGER: usize = 1;
const LOG: usize = 2;
const COMMIT: usize = 3;
const DIFF: usize = 4;
const GIT: usize = 5;
const HOOKS: usize = 6;
const NETWORK: usize = 7;
const DIALOGS: usize = 8;
const SAVED: usize = 9;
const ADVANCED_CATEGORY: usize = 10;

/// A page TortoiseGit has and KoopaGit removed: search lists it as not
/// available, at the place TortoiseGit shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Removed {
    pub label: &'static str,
    /// Index into [`categories`].
    pub category: usize,
    /// The section title of its place; empty when the category is the place.
    pub section: &'static str,
    /// What it does in TortoiseGit, and why KoopaGit has no use for it.
    pub help: &'static str,
}

/// The stub pages of `docs/divergences.md`, removed from the dialog (#204).
pub const REMOVED_PAGES: &[Removed] = &[
    Removed {
        label: "Credential",
        category: GIT,
        section: "",
        help: "In TortoiseGit, a page to choose git's credential helper. In KoopaGit, the First Start Wizard sets the helper.",
    },
    Removed {
        label: "Issue Tracker Integration",
        category: HOOKS,
        section: "",
        help: "In TortoiseGit, a page for issue tracker plugins, which are Windows COM providers. KoopaGit has no plugins. Use Issue tracker in a repository.",
    },
    Removed {
        label: "Icon Set",
        category: FILE_MANAGER,
        section: "",
        help: "In TortoiseGit, a page to choose the icon set of Explorer's overlays. KoopaGit draws one icon set on each platform.",
    },
];

/// The name of the platform's file manager, as the context menu section says it.
#[cfg(windows)]
pub const FILE_MANAGER_NAME: &str = "Explorer";
#[cfg(target_os = "macos")]
pub const FILE_MANAGER_NAME: &str = "Finder";
#[cfg(not(any(windows, target_os = "macos")))]
pub const FILE_MANAGER_NAME: &str = "the file manager";

/// The context menu section's description (point 32 of the #204 spec).
#[cfg(windows)]
pub const CONTEXT_MENU_DESCRIPTION: &str = "When you right-click a file or folder in Explorer, KoopaGit adds its entries to that menu. Most entries sit in a KoopaGit submenu, so the menu stays short.";
#[cfg(target_os = "macos")]
pub const CONTEXT_MENU_DESCRIPTION: &str = "When you right-click a file or folder in Finder, KoopaGit adds its entries to that menu. Most entries sit in a KoopaGit submenu, so the menu stays short.";
#[cfg(not(any(windows, target_os = "macos")))]
pub const CONTEXT_MENU_DESCRIPTION: &str = "When you right-click a file or folder in the file manager, KoopaGit adds its entries to that menu. Most entries sit in a KoopaGit submenu, so the menu stays short.";

/// The legend above the context menu table.
pub const CONTEXT_MENU_LEGEND: &str = "Top level: the entry sits directly in the menu, not in the KoopaGit submenu. Only with Shift: the entry shows only when you hold Shift while you right-click.";

/// The config levels sentence under the "Config source:" radios.
pub const CONFIG_LEVELS: &str = "Git reads each value from several files. Effective shows the value git uses. Local is this repository's .git/config, Project is the .tgitconfig file in the repository, Global is your own config for every repository, and System applies to every user of this computer. Your changes are saved to the file chosen in Save to.";
/// [`CONFIG_LEVELS`] for a section without the Project level.
pub const CONFIG_LEVELS_NO_PROJECT: &str = "Git reads each value from several files. Effective shows the value git uses. Local is this repository's .git/config, Global is your own config for every repository, and System applies to every user of this computer. Your changes are saved to the file chosen in Save to.";

/// One section of a category: today's property page, or a part of one.
#[derive(Debug, Clone)]
pub struct Page {
    /// Upstream's `/page:` name, or a new one for a split page.
    pub id: &'static str,
    /// The section's title.
    pub label: &'static str,
    /// Index into [`categories`].
    pub category: usize,
    /// The muted text under the title; empty for none.
    pub description: &'static str,
    /// More `/page:` names that open this section.
    pub aliases: &'static [&'static str],
    pub special: Special,
    /// `Some(honor_project)` when the section has the config-source selector.
    pub config_source: Option<bool>,
    pub options: Vec<Opt>,
}

impl Page {
    fn new(category: usize, id: &'static str, label: &'static str, options: Vec<Opt>) -> Self {
        Page {
            id,
            label,
            category,
            description: "",
            aliases: &[],
            special: Special::None,
            config_source: None,
            options,
        }
    }

    fn special(mut self, special: Special) -> Self {
        self.special = special;
        self
    }

    fn config(mut self, honor_project: bool) -> Self {
        self.config_source = Some(honor_project);
        self.description = if honor_project {
            CONFIG_LEVELS
        } else {
            CONFIG_LEVELS_NO_PROJECT
        };
        self
    }

    fn describe(mut self, text: &'static str) -> Self {
        self.description = text;
        self
    }

    fn aliases(mut self, ids: &'static [&'static str]) -> Self {
        self.aliases = ids;
        self
    }
}

/// What the page builder needs to know about the environment.
#[derive(Debug, Clone, Default)]
pub struct Env {
    pub in_repo: bool,
    pub git_version: String,
    pub xdg_config_exists: bool,
    pub is_windows: bool,
}

/// The sections in dialog order: category by category, and within each
/// category in the order of the #204 spec (point 8).
pub fn pages(env: &Env) -> Vec<Page> {
    let mut v = vec![
        Page::new(GENERAL, "main", "Language and theme", language_theme()),
        Page::new(GENERAL, "gitexe", "Git program", git_program(env)),
        Page::new(GENERAL, "color1", "File status colours", status_colours())
            .describe("KoopaGit stores these colours for TortoiseGit's file lists. Its own lists use the theme's status colours for now."),
        Page::new(
            GENERAL,
            "alternativeeditor",
            "Alternative editor",
            alternative_editor(env),
        ),
        Page::new(FILE_MANAGER, "look", "Context menu", context_menu())
            .special(Special::ContextMenu)
            .describe(CONTEXT_MENU_DESCRIPTION)
            .aliases(&["extmenu"]),
        Page::new(FILE_MANAGER, "overlay", "Icon overlays", overlays(env))
            .describe("The small status icons the file manager draws on files and folders in a repository.")
            .aliases(&["overlays"]),
        Page::new(LOG, "dialog", "Commit list", commit_list()),
        Page::new(LOG, "avatars", "Avatars", avatars()),
        Page::new(LOG, "describe", "Describe", describe()),
        Page::new(LOG, "color2", "Graph colours", graph_colours())
            .describe("The colours of the refs and branch lines in the Log's graph.")
            .aliases(&["color3"]),
        Page::new(
            LOG,
            "revgraph",
            "Revision graph colours",
            revision_graph_colours(),
        ),
        Page::new(COMMIT, "commitdlg", "Commit dialog", commit_dialog()),
        Page::new(COMMIT, "dialog3", "Project rules", project_rules()).config(true),
        Page::new(DIFF, "diff", "Diff viewer", diff_viewer()),
        Page::new(DIFF, "merge", "Merge tool", merge_tool()),
        Page::new(DIFF, "udiff", "Unified diff viewer", udiff()),
        Page::new(DIFF, "blame", "Blame viewer", blame()),
        Page::new(GIT, "gitconfig", "Config values", git(env))
            .config(false)
            .aliases(&["gitcredential"]),
    ];
    if env.in_repo {
        v.push(Page::new(GIT, "gitremote", "Remotes", remote(env)).special(Special::Remote));
    }
    v.push(
        Page::new(HOOKS, "hooks", "Hook scripts", hooks())
            .special(Special::Hooks)
            .describe("A hook runs a command of yours before or after an action, such as before a commit. Hooks are kept in KoopaGit's settings, not in the repository."),
    );
    if env.in_repo {
        v.push(
            Page::new(HOOKS, "bugtraqconfig", "Issue tracker", bugtraq_config())
                .config(true)
                .aliases(&["bugtraq"]),
        );
    }
    v.extend([
        Page::new(NETWORK, "proxy", "Proxy and SSH", network()),
        Page::new(NETWORK, "smtp", "Email", email()),
        Page::new(
            DIALOGS,
            "dialog2",
            "Progress and other dialogs",
            progress_dialogs(),
        ),
        Page::new(SAVED, "save", "Saved data", saved_data(env)),
        Page::new(SAVED, "actionlog", "Action log", action_log()),
        Page::new(ADVANCED_CATEGORY, "advanced", "Advanced", vec![])
            .special(Special::Advanced)
            .describe("Only change these values if you know what you are doing."),
    ]);
    v
}

/// The section `/page:` opens (`Settings.cpp:197-215`): the section with that
/// id or alias, else Git › Config values inside a repository, else General ›
/// Language and theme. `bugtraq` opens Hook scripts outside a repository.
pub fn default_page(pages: &[Page], requested: Option<&str>, in_repo: bool) -> usize {
    let find = |id: &str| {
        pages
            .iter()
            .position(|p| p.id == id)
            .or_else(|| pages.iter().position(|p| p.aliases.contains(&id)))
    };
    if let Some(r) = requested {
        if let Some(i) = find(r) {
            return i;
        }
        if r == "bugtraq"
            && let Some(i) = find("hooks")
        {
            return i;
        }
    }
    find(if in_repo { "gitconfig" } else { "main" }).unwrap_or(0)
}

fn language_theme() -> Vec<Opt> {
    vec![
        Opt::new(
            "Language:",
            Kind::Combo {
                labels: strings(&["English (United States)"]),
                values: Some(strings(&["1033"])),
            },
            Store::Reg("LanguageID", "1033"),
        )
        .help("The language of KoopaGit's dialogs and menus. KoopaGit is in English only for now."),
        // KoopaGit addition: Classic is TortoiseGit's look (docs/divergences.md).
        combo_index(
            "Theme:",
            crate::window::THEME_KEY,
            "0",
            &["Classic", "Light", "Dark"],
        )
        .help("Classic looks like TortoiseGit and follows the system colours. Light and Dark are a modern look. A change applies to windows opened afterwards."),
        check(
            "Automatically check for newer versions every week",
            "VersionCheck",
            true,
        )
        .unavailable()
        .help("TortoiseGit asks its website once a week whether a newer version exists. KoopaGit has no update server, so it never checks."),
        button("Re-run First Start Wizard", Action::FirstStartWizard)
            .help("Opens the first start wizard again, where you choose the SSH client and how git keeps your passwords."),
    ]
}

fn git_program(env: &Env) -> Vec<Opt> {
    vec![
        text("Git.exe Path:", "MSysGit", "")
            .help(if env.is_windows {
                "The folder that holds git.exe. Leave it empty to use the git found on PATH."
            } else {
                "The folder that holds the git program. Leave it empty to use the git found on PATH."
            }),
        button("Browse...", Action::BrowseFolder("MSysGit")),
        text("Extra PATH:", "MSysGitExtra", "")
            .help("More folders to put on PATH when KoopaGit runs git, for example for the programs a hook or a credential helper needs."),
        note(&format!("Version: {}", env.git_version)),
        button("Show Environment Variables", Action::ShowEnvironment)
            .help("Opens a text file with the environment variables KoopaGit passes to git."),
    ]
}

fn commit_list() -> Vec<Opt> {
    vec![
        combo_index(
            "Default limitation of log messages:",
            r"LogDialog\NumberOfLogsScale",
            "0",
            &[
                "No limitation",
                "Last selected date",
                "Last N commit(s)",
                "Last N year(s)",
                "Last N month(s)",
                "Last N week(s)",
            ],
        )
        .help("How many commits the Log loads when it opens."),
        number("N:", r"LogDialog\NumberOfLogs", "1")
            .help("The number of commits, years, months or weeks for the limitation above."),
        text("Font for log messages:", "LogFontName", "Consolas")
            .help("The font of the commit messages in the Log."),
        number("Font size:", "LogFontSize", "9")
            .help("The size of that font, in points."),
        check(
            "Short date/time format in log messages",
            "LogDateFormat",
            true,
        )
        .help("Shows dates in the short format, without seconds."),
        check("Relative Times in log", "RelativeTimes", false)
            .help("Shows dates as \"2 days ago\" instead of a date and a time."),
        check("Show asterisk log prefix", "AsteriskLogPrefix", true)
            .help("Puts \"* \" before the subject and before \"Notes:\" in the Log's message pane."),
        check(
            "Use system locale for date/time",
            "UseSystemLocaleForDates",
            true,
        )
        .help("Formats dates the way your system settings say. Off, dates are in ISO format."),
        check(
            "Can double-click in log list to compare with previous revision",
            "DiffByDoubleClickInLog",
            false,
        )
        .help("A double-click on a commit compares it with its parent. Off, a double-click shows the commit's changed files."),
        check("Abbreviate renamings", "AbbreviateRenamings", false)
            .help("Shows a renamed file as \"dir/{old => new}\" instead of both full paths."),
        check("Symbolize ref names", "SymbolizeRefNames", false)
            .help("Draws a symbol before each ref label instead of the words \"origin/\" or \"tags/\"."),
        check(
            "Draw tag/branch labels on right side",
            "DrawTagsBranchesOnRightSide",
            false,
        )
        .help("Draws the branch and tag labels after the commit message instead of before it."),
        check(
            "Display subject and body of commit messages",
            "FullCommitMessageOnLogLine",
            false,
        )
        .help("Shows the whole commit message in the list, not only its first line."),
        check(
            "Display branch revision number",
            "ShowBranchRevisionNumber",
            false,
        )
        .help("Shows how many commits each commit is from the start of its branch."),
    ]
}

fn avatars() -> Vec<Opt> {
    vec![
        check("Enable Gravatar", "EnableGravatar", false)
            .help("Shows the author's picture from Gravatar in the Log. KoopaGit sends a hash of the author's email address to the server."),
        text(
            "Gravatar URL:",
            "GravatarUrl",
            "https://gravatar.com/avatar/%HASH%?d=identicon",
        )
        .help("The address the pictures come from. %HASH% stands for the hash of the email address."),
    ]
}

fn describe() -> Vec<Opt> {
    vec![
        check("Show describe in log", "ShowDescribe", false)
            .help("Adds a column with the output of git describe: the nearest tag and the distance to it."),
        combo_index(
            "Describe Strategy",
            "DescribeStrategy",
            "0",
            &["Annotated tags", "All tags", "All refs"],
        )
        .help("Which refs git describe may name: annotated tags only, all tags, or all refs."),
        number("Abbreviated size", "DescribeAbbreviatedSize", "7")
            .help("How many characters of the commit id git describe shows."),
        check("Always show long format", "DescribeAlwaysLong", false)
            .help("Shows the long format, with the distance and the commit id, even on a tagged commit."),
        check(
            "Only follow first parent",
            "DescribeOnlyFollowFirstParent",
            false,
        )
        .help("Looks for the nearest tag only along the first parent of merge commits."),
    ]
}

fn progress_dialogs() -> Vec<Opt> {
    vec![
        combo_index(
            "Autoclose Git.exe dialog:",
            "AutoCloseGitProgress",
            "0",
            &[
                "Close manually",
                "Auto-close if no further options are available",
                "Auto-close if no errors",
            ],
        )
        .help("When the progress dialog closes by itself after git ends: never, when it offers no next step, or when git reports no error."),
        check(
            "Use recycle bin when reverting",
            "RevertWithRecycleBin",
            true,
        )
        .help("Revert moves the old content of a file to the trash first, so you can get it back."),
        check(
            "Confirm to kill running git process",
            "ConfirmKillProcess",
            false,
        )
        .help("Asks before Abort stops a git command that is still running."),
        check(
            "Randomize Sync Dialog startup position",
            "SyncDialogRandomPos",
            false,
        )
        .help("Opens the Sync dialog at a slightly different place each time."),
        check(
            "Hide unchanged refs in Ref Compare List",
            "RefCompareHideUnchanged",
            false,
        )
        .unavailable()
        .help("TortoiseGit lists the refs a pull or fetch changed and can hide the others. KoopaGit has no such list."),
        check(
            "Show git.exe execution timings and timestamp",
            "ShowGitexeTimings",
            true,
        )
        .help("The progress dialog shows when git started and how long it ran."),
        check("Sort tag list in reversed order", "SortTagsReversed", false)
            .help("Lists tags from Z to A in the dialogs that list tags."),
        check("Disable sounds", "NoSounds", false)
            .unavailable()
            .help("TortoiseGit plays a sound when an action fails or ends with a warning. KoopaGit plays no sounds."),
        check(
            "Include FETCH_HEAD in branch selection boxes",
            "BranchesIncludeFetchHead",
            true,
        )
        .help("Lists FETCH_HEAD, the last fetched commit, among the branches you can choose."),
        check("Use .mailmap", "UseMailmap", true)
            .help("Shows authors by the names and addresses the repository's .mailmap file gives."),
    ]
}

fn commit_dialog() -> Vec<Opt> {
    vec![
        check(
            "Use auto-completion of file paths and keywords",
            "Autocompletion",
            true,
        )
        .unavailable()
        .help("TortoiseGit completes file names and code words while you type a commit message. KoopaGit's message editor has no completion."),
        number(
            "Timeout in seconds to stop the auto-completion parsing",
            "AutocompleteParseTimeout",
            "5",
        )
        .unavailable()
        .help("How long TortoiseGit reads files for its completion list. KoopaGit's message editor has no completion."),
        number(
            "Max. items to keep in the log message history",
            "MaxHistoryItems",
            "25",
        )
        .help("How many of your earlier commit messages the Commit dialog keeps to choose from."),
        check("Select items automatically", "SelectFilesForCommit", true)
            .help("The Commit dialog opens with the changed files ticked."),
        check(
            "Do not auto-select \"missing\" files (deleted, but unstaged)",
            "AutoselectMissingFiles",
            false,
        )
        .help("Leaves files you deleted without git unticked when the Commit dialog opens."),
        check(
            "Strip lines starting with \"#\" in commit message",
            "StripCommentedLines",
            false,
        )
        .help("Removes lines that start with # from the message before the commit, as git commit does."),
    ]
}

fn project_rules() -> Vec<Opt> {
    vec![
        git_combo(
            "Language:",
            "tgit.projectlanguage",
            &["", "(auto)", "(disable)", "English (United States)"],
            &["", "0", "-1", "1033"],
        )
        .unavailable()
        .help("The language of the project's commit messages, for TortoiseGit's spell checker. KoopaGit has no spell checker."),
        Opt::new(
            "Minimum number of chars for a commit message: Limit:",
            Kind::Number,
            Store::Git("tgit.logminsize"),
        )
        .inherit()
        .help("The Commit dialog's OK stays off until the message has this many characters."),
        Opt::new(
            "Char position where to show a border line in commit text boxes: Border:",
            Kind::Number,
            Store::Git("tgit.logwidthmarker"),
        )
        .inherit()
        .unavailable()
        .help("TortoiseGit draws a line at this column of the message editor. KoopaGit's message editor draws no border line."),
        git_combo(
            "Warn on missing Signed-Off-By on commit",
            "tgit.warnnosignedoffby",
            &["", "true", "false"],
            &["", "true", "false"],
        )
        .help("Asks before a commit whose message has no Signed-off-by line."),
        git_text("Overlay Icon:", "tgit.icon")
            .unavailable()
            .help("An icon TortoiseGit draws over the taskbar buttons of the project's windows. KoopaGit cannot draw on taskbar buttons."),
    ]
}

fn git(env: &Env) -> Vec<Opt> {
    let mut v = vec![
        group("User Info"),
        git_text("Name:", "user.name")
            .help("Your name, as git writes it into each commit you make (user.name)."),
        git_text("Email:", "user.email")
            .help("Your email address, as git writes it into each commit you make (user.email)."),
        git_text("Signing key ID:", "user.signingkey")
            .help("The key git signs commits and tags with, when signing is on (user.signingkey)."),
        group("Auto CrLf convert"),
        git_combo(
            "AutoCrLf:",
            "core.autocrlf",
            &["", "false", "true", "input"],
            &["", "false", "true", "input"],
        )
        .help("true: git turns line ends into CRLF on checkout and LF on commit. input: LF on commit only. false: no change."),
        git_combo(
            "SafeCrLf:",
            "core.safecrlf",
            &["", "false", "true", "warn"],
            &["", "false", "true", "warn"],
        )
        .help("What git does when a line end change could not be undone: true refuses, warn only warns."),
        Opt::new("QuotePath", Kind::TriState, Store::Git("core.quotepath")).help(
            "On, git writes file names with special characters as escaped codes. Off, it writes them as they are.",
        ),
        Opt::new("Prune", Kind::TriState, Store::Git("fetch.prune"))
            .help("A fetch also removes remote branches that are gone on the server (fetch.prune)."),
        group("Edit config files"),
        button("Edit local .git/config", Action::EditLocalConfig)
            .needs_repo()
            .help("Opens this repository's config file in the editor."),
        button("Edit .tgitconfig", Action::EditProjectConfig)
            .needs_repo()
            .help("Opens the project's .tgitconfig file in the editor."),
        button("View effective config", Action::ViewEffectiveConfig)
            .help("Opens a list of every value git uses here, and the file each comes from."),
        button("Edit global .gitconfig", Action::EditGlobalConfig)
            .help("Opens your own config file, used by every repository, in the editor."),
    ];
    if env.xdg_config_exists {
        v.push(
            button("Edit global XDG git/config", Action::EditXdgConfig)
                .help("Opens your second global config file, git/config in the XDG config folder."),
        );
    }
    v.push(
        button("Edit systemwide gitconfig", Action::EditSystemConfig).help(
            "Opens the config file for every user of this computer. Only when you may write it.",
        ),
    );
    v.push(
        button("View systemwide gitconfig", Action::ViewSystemConfig)
            .help("Opens the config file for every user of this computer, to read it."),
    );
    v
}

fn remote(env: &Env) -> Vec<Opt> {
    let mut v = vec![
        Opt::new("Remote:", Kind::Text, Store::Remote(RemoteField::Name))
            .help("The remote's short name, such as origin."),
        button("Rename", Action::RemoteRename),
        Opt::new("URL:", Kind::Text, Store::Remote(RemoteField::Url))
            .help("The address git fetches from and pushes to."),
        Opt::new("Push URL:", Kind::Text, Store::Remote(RemoteField::PushUrl))
            .help("A different address for pushes only. Leave it empty to push to the URL."),
    ];
    if env.is_windows {
        v.push(
            Opt::new(
                "Putty Key:",
                Kind::Text,
                Store::Remote(RemoteField::PuttyKey),
            )
            .help("The PuTTY key file that logs you in to this remote."),
        );
    }
    v.extend([
        Opt::new(
            "Tags:",
            Kind::Combo {
                labels: strings(&["Reachable", "None", "All"]),
                values: None,
            },
            Store::Remote(RemoteField::Tags),
        )
        .help("Which tags a fetch gets: those on fetched commits, none, or all."),
        Opt::new(
            "Push Default",
            Kind::Check,
            Store::Remote(RemoteField::PushDefault),
        )
        .help("Push to this remote when no remote is named (remote.pushdefault)."),
        Opt::new("Prune", Kind::TriState, Store::Remote(RemoteField::Prune))
            .help("A fetch from this remote removes branches that are gone on the server."),
        button("Add New/Save", Action::RemoteSave),
        button("Remove", Action::RemoteRemove),
    ]);
    v
}

fn context_menu() -> Vec<Opt> {
    vec![
        check(
            "Hide Menus for unversioned paths",
            "HideMenusForUnversionedItems",
            false,
        )
        .help("KoopaGit adds no entries to the menu of a file or folder outside a repository, unless you hold Shift while you right-click."),
        multiline(
            "Do not show the context menu for the following paths:",
            "NoContextPaths",
        )
        .help("One path per line. KoopaGit adds no entries to the menu of these paths and the files and folders under them."),
        // "Enable drag context menu" is not shown: KoopaGit has no
        // right-drag menu, so nothing reads `EnableDragContextMenu`.
    ]
}

fn overlays(env: &Env) -> Vec<Opt> {
    let mut v = vec![
        check(
            "Unversioned files mark parent folder as modified",
            "UnversionedAsModified",
            false,
        )
        .help("A folder that holds new, unversioned files gets the Modified icon. Needs the Default status cache."),
        check(
            "Show status of subrepositories in parent folders",
            "TGitCacheRecurseSubmodules",
            false,
        )
        .help("A folder shows as modified when a submodule under it has changes. Needs the Default status cache."),
    ];
    // Windows only: Explorer can run elevated (docs/divergences.md).
    if env.is_windows {
        v.push(
            check(
                "Disable status cache for elevated processes",
                "ShowOverlaysOnlyNonElevated",
                false,
            )
            .help("Explorer windows that run as administrator show no status icons."),
        );
    }
    v.extend(vec![
        group("Status cache"),
        Opt::new(
            "",
            Kind::Radio {
                labels: strings(&["Default", "Shell Extended", "Shell", "None"]),
                values: strings(&["1", "3", "2", "0"]),
            },
            Store::Reg("CacheType", "1"),
        )
        .help("How the status for the icons is found. KoopaGit reads it for each folder it shows; Shell modes work like Default. None shows no icons at all."),
        multiline("Exclude paths:", "OverlayExcludeList")
            .help("One path per line. Files and folders under these paths get no status icons. A path that ends in ? covers only that folder."),
        multiline("Include paths:", "OverlayIncludeList")
            .help("One path per line. Paths here get icons even when they are under an excluded path."),
        check(
            "Show excluded folders as normal",
            "ShowExcludedAsNormal",
            true,
        )
        .help("An excluded folder that is in a repository gets the Normal icon instead of none."),
        group("Enabled Overlay Handlers"),
        check("Ignored", "ShowIgnoredOverlay", true)
            .help("Draws an icon on ignored files and folders."),
        check("Unversioned", "ShowUnversionedOverlay", true)
            .help("Draws an icon on new files that git does not track yet."),
    ]);
    v
}

fn diff_viewer() -> Vec<Opt> {
    let mut v = prog(
        "Configure the program used for comparing different revisions of files",
        "Diff",
        "KoopaGitMerge",
        "The program that compares two versions of a file. External runs your own program with the command line below.",
    );
    v.push(note(
        "External diff tools receive %base and %mine (plus %bname, %yname) placeholders.",
    ));
    v.extend(prog(
        "Configure viewer program for GNU diff files (patch files)",
        "DiffViewer",
        "KoopaGitUDiff",
        "The program that shows a patch or unified diff. External runs your own program with the command line below.",
    ));
    // KoopaGit: the font of the built-in diff (TortoiseGitMerge's own font
    // settings; KoopaGit defaults, docs/divergences.md).
    v.extend([
        group("Font"),
        text("Font:", r"TortoiseGitMerge\LogFontName", "Cascadia Code").help(
            "The font of the built-in diff view in the Log, Compare Revisions and KoopaGitMerge.",
        ),
        number("Font size:", r"TortoiseGitMerge\LogFontSize", "13")
            .help("The size of that font, in pixels."),
        number("Tab size:", r"TortoiseGitMerge\TabSize", "4")
            .help("How many spaces a tab is wide in the built-in diff view, from 1 to 64."),
    ]);
    // KoopaGit: TortoiseGitMerge's View > Collapse, shown on this page with
    // KoopaGit's default (docs/divergences.md).
    v.extend([
        group("View"),
        check("Collapse unchanged lines", r"TortoiseGitMerge\Collapsed", true).help(
            "The built-in diff view opens each file with long runs of unchanged lines folded into bars. Clear it to see the whole file each time a file opens. The ≡ button switches the file on screen.",
        ),
    ]);
    v
}

fn merge_tool() -> Vec<Opt> {
    let mut v = prog(
        "Configure the program used for resolving conflicted files",
        "Merge",
        "KoopaGitMerge",
        "The program that helps you resolve a conflicted file. External runs your own program with the command line below.",
    );
    v.push(
        Opt::new(
            "Block KoopaGit while executing the external merge tool",
            Kind::Check,
            Store::BlockTrust(false),
        )
        .help("KoopaGit always waits for the tool to end. This option and the next decide what happens then."),
    );
    v.push(
        Opt::new(
            "Trust the exitcode of the external merge tool for auto resolving",
            Kind::Check,
            Store::BlockTrust(true),
        )
        .help(
            "When the tool ends without an error, KoopaGit marks the file resolved without asking.",
        ),
    );
    v
}

fn saved_data(env: &Env) -> Vec<Opt> {
    [
        ClearTarget::UrlHistory,
        ClearTarget::LogMessages,
        ClearTarget::LogCache,
        ClearTarget::DialogSizes,
        ClearTarget::Authentication,
        ClearTarget::TempFiles,
        ClearTarget::StoredDecisions,
    ]
    .into_iter()
    .map(|t| {
        let o = Opt::new(t.label(), Kind::Clear(t), Store::None).help(t.help());
        // Only Windows can list the stored git credentials (docs/divergences.md).
        if t == ClearTarget::Authentication && !env.is_windows {
            o.unavailable()
        } else {
            o
        }
    })
    .collect()
}

fn action_log() -> Vec<Opt> {
    vec![
        number(
            "Max. lines in action log",
            "MaxLinesInLogfile",
            "4000",
        )
        .help("The action log lists the git commands the progress dialog ran. Older lines are dropped above this count."),
        button("Show", Action::ShowActionLog).help("Opens the action log in the editor."),
        button("Clear", Action::ClearActionLog).help("Deletes the action log."),
    ]
}

fn color(label: &str, key: &'static str, default: &'static str) -> Opt {
    Opt::new(label, Kind::Color, Store::Reg(key, default))
}

/// Colors 1, group "Status and action colors" (`IDD_SETTINGSCOLORS_1`,
/// `Colors.cpp:25-53`). Defaults are `COLORREF`s.
fn status_colours() -> Vec<Opt> {
    vec![
        color(
            "possible or real conflict/obstructed",
            r"Colors\Conflict",
            "255",
        )
        .help("The colour of conflicted files."),
        color("added files", r"Colors\Added", "6553700").help("The colour of added files."),
        color("missing/deleted/replaced", r"Colors\Deleted", "100")
            .help("The colour of deleted, missing and replaced files."),
        color("merged", r"Colors\Merged", "25600").help("The colour of merged files."),
        color("modified/copied", r"Colors\Modified", "10498560")
            .help("The colour of modified and copied files."),
        color("renamed", r"Colors\Renamed", "16711680").help("The colour of renamed files."),
        check("Dark theme", "DarkTheme", false)
            .help("TortoiseGit's dark mode switch. KoopaGit keeps it, but uses Theme in Language and theme instead."),
        button("Restore Default", Action::RestoreDefaults)
            .help("Sets the colours of this section back to their defaults."),
    ]
}

/// Colors 1, group "Revision graph".
fn revision_graph_colours() -> Vec<Opt> {
    vec![
        color("Note node", r"Colors\NoteNode", "41120")
            .help("The colour of commits that have a git note, in the revision graph."),
        color("Unknown ref-types", r"Colors\OtherRef", "14737632")
            .help("The colour of refs that are not branches or tags, in the revision graph."),
        check(
            "Use local branch color for current branch",
            r"TortoiseProc\Graph\RevGraphUseLocalForCur",
            false,
        )
        .restorable()
        .help("Draws the current branch in the local branch colour instead of its own."),
        button("Restore Default", Action::RestoreDefaults)
            .help("Sets the colours and the option of this section back to their defaults."),
    ]
}

/// Colors 2 (`IDD_SETTINGSCOLORS_2`) and Colors 3 (`IDD_SETTINGSCOLORS_3`,
/// `SettingsColors3.cpp:89-92`).
fn graph_colours() -> Vec<Opt> {
    vec![
        group("Log Graphic"),
        color("Current Branch", r"Colors\CurrentBranch", "200")
            .help("The label colour of the branch you are on."),
        color("Local Branch", r"Colors\LocalBranch", "49920")
            .help("The label colour of your local branches."),
        color("Remote Branch", r"Colors\RemoteBranch", "11197951")
            .help("The label colour of remote branches."),
        color("Tag", r"Colors\Tag", "65535").help("The label colour of tags."),
        color("Filter match", r"Colors\FilterMatch", "200")
            .help("The colour of the text that matches the Log's filter."),
        group("Log Branch Line"),
        color("LINE1", r"Colors\BranchLine1", "0")
            .help("The colour of the 1st branch line. The lines take the eight colours in turn."),
        color("LINE2", r"Colors\BranchLine2", "255").help("The colour of the 2nd branch line."),
        color("LINE3", r"Colors\BranchLine3", "65280").help("The colour of the 3rd branch line."),
        color("LINE4", r"Colors\BranchLine4", "16711680")
            .help("The colour of the 4th branch line."),
        color("LINE5", r"Colors\BranchLine5", "8421504").help("The colour of the 5th branch line."),
        color("LINE6", r"Colors\BranchLine6", "32896").help("The colour of the 6th branch line."),
        color("LINE7", r"Colors\BranchLine7", "8421376").help("The colour of the 7th branch line."),
        color("LINE8", r"Colors\BranchLine8", "8388736").help("The colour of the 8th branch line."),
        number("Line width", r"TortoiseProc\Graph\LogLineWidth", "2")
            .restorable()
            .help("How wide the branch lines are, in pixels."),
        number("Node size", r"TortoiseProc\Graph\LogNodeSize", "10")
            .restorable()
            .help("How big the commit dots on the lines are, in pixels."),
        button("Restore Default", Action::RestoreDefaults)
            .help("Sets the colours, the line width and the node size back to their defaults."),
    ]
}

/// Alternative editor (`IDD_SETTINGSPROGSALTERNATIVEEDITOR`).
fn alternative_editor(env: &Env) -> Vec<Opt> {
    let help = "The editor for config files and for \"View revision in alternative editor\". Custom runs your own program; it should handle Unix line ends.";
    vec![
        note("Configure alternative editor. Preferably one which can handle *nix line endings."),
        Opt::new(
            "",
            Kind::Radio {
                labels: strings(&[
                    if env.is_windows {
                        "Notepad"
                    } else {
                        "System default editor"
                    },
                    "Custom",
                ]),
                values: strings(&["0", "1"]),
            },
            Store::ProgMode("AlternativeEditor"),
        )
        .help(help),
        Opt::new("", Kind::Text, Store::ProgPath("AlternativeEditor")).help(help),
        button("...", Action::BrowseFile("AlternativeEditor")),
    ]
}

/// Hook Scripts (`IDD_SETTINGSHOOKS` + `IDD_SETTINGSHOOKCONFIG`).
fn hooks() -> Vec<Opt> {
    let types: Vec<&str> = koopagit_core::hooks::HookType::ALL
        .iter()
        .map(|t| t.label())
        .collect();
    vec![
        Opt::new("Enable", Kind::Check, Store::Hook(HookField::Enabled))
            .help("Off, KoopaGit keeps the hook but does not run it."),
        Opt::new(
            "Hook Type:",
            Kind::Combo {
                labels: strings(&types),
                values: None,
            },
            Store::Hook(HookField::Type),
        )
        .help("The step the hook runs at, such as Start Commit (when the Commit dialog opens) or Pre-Commit (before the commit is made)."),
        Opt::new(
            "Run for this repository",
            Kind::Check,
            Store::Hook(HookField::ThisRepository),
        )
        .needs_repo()
        .help("Sets the path below to this repository's working tree."),
        Opt::new(
            "Run when working tree path is under:",
            Kind::Text,
            Store::Hook(HookField::Path),
        )
        .help("The hook runs only for working trees in this folder. * runs it for every working tree."),
        button("...", Action::HookBrowsePath),
        Opt::new(
            "Command Line To Execute:",
            Kind::Text,
            Store::Hook(HookField::Command),
        )
        .help("The program to run, with its arguments."),
        button("...", Action::HookBrowseCommand),
        Opt::new(
            "Wait for the script to finish",
            Kind::Check,
            Store::Hook(HookField::Wait),
        )
        .help("KoopaGit waits until the command ends before it goes on."),
        Opt::new(
            "Hide the script while running",
            Kind::Check,
            Store::Hook(HookField::Hide),
        )
        .help("TortoiseGit runs the command without a console window. KoopaGit never shows one, so this changes nothing."),
        button("Add New/Save", Action::HookSave),
        button("Copy", Action::HookCopy),
        button("Remove", Action::HookRemove),
        note("Use * as path to run a hook script for every working tree."),
    ]
}

/// Issue Tracker Config (`IDD_SETTINGSBUGTRAQ_CONFIG`).
fn bugtraq_config() -> Vec<Opt> {
    let yes_no = |label: &str, key: &'static str, help: &'static str| {
        git_combo(label, key, &["", "true", "false"], &["", "true", "false"]).help(help)
    };
    vec![
        group("BugTraq"),
        git_text("bugtraq.url", "bugtraq.url")
            .help("The address of an issue, with %BUGID% where the issue number goes. The Log links issue numbers to it."),
        yes_no(
            "bugtraq.warningifnoissue",
            "bugtraq.warnifnoissue",
            "true: the Commit dialog asks before a commit whose message names no issue.",
        ),
        git_text("bugtraq.message", "bugtraq.message")
            .help("The line the Commit dialog adds for the issue number, with %BUGID% where the number goes."),
        yes_no(
            "bugtraq.append",
            "bugtraq.append",
            "true: that line goes at the end of the message. false: at the start.",
        ),
        git_text("bugtraq.label", "bugtraq.label")
            .help("The label of the issue number field in the Commit dialog, such as \"Issue:\"."),
        yes_no(
            "bugtraq.number",
            "bugtraq.number",
            "true: the issue number field takes digits only.",
        ),
        Opt::new(
            "bugtraq.logregex",
            Kind::Multiline,
            Store::Git("bugtraq.logregex"),
        )
        .inherit()
        .help("Regular expressions that find issue numbers in a message: one line for the number, or two lines (the message part, then the number)."),
        button("Test", Action::BugtraqTest)
            .help("Opens the Bugtraq Regex Tester, which shows what the expressions find in a sample message."),
        group("IBugTraqProvider"),
        git_text("Provider uuid win32:", "bugtraq.provideruuid")
            .help("TortoiseGit's issue tracker plugin (a Windows COM object) for 32-bit Windows. KoopaGit stores it but runs no plugins."),
        git_text("Provider uuid x64:", "bugtraq.provideruuid64")
            .help("The same plugin for 64-bit Windows. KoopaGit stores it but runs no plugins."),
        git_text("Provider parameters:", "bugtraq.providerparams")
            .help("Parameters for that plugin. KoopaGit stores them but runs no plugins."),
    ]
}

/// Keys of the proxy settings (`SetProxyPage.cpp:33-37`). The "enabled" flag
/// is koopagit's own: upstream derives it from `http.proxy` being set.
pub const PROXY_ENABLED: &str = r"Git\Servers\global\http-proxy-enabled";
pub const PROXY_HOST: &str = r"Git\Servers\global\http-proxy-host";
pub const PROXY_PORT: &str = r"Git\Servers\global\http-proxy-port";
pub const PROXY_USER: &str = r"Git\Servers\global\http-proxy-username";
pub const PROXY_PASSWORD: &str = r"Git\Servers\global\http-proxy-password";
pub const SSH_CLIENT: &str = "SSH";

/// Network (`IDD_SETTINGSPROXY`).
fn network() -> Vec<Opt> {
    vec![
        check("Enable Proxy Server", PROXY_ENABLED, false)
            .help("Git reaches HTTP servers through the proxy below. Apply writes it to http.proxy in your global git config."),
        group("Proxy Settings"),
        text("Server address:", PROXY_HOST, "").help("The proxy's host name or address."),
        number("Port:", PROXY_PORT, "").help("The proxy's port."),
        text("Username:", PROXY_USER, "")
            .help("Your user name at the proxy, when it asks for one."),
        text("Password:", PROXY_PASSWORD, "")
            .help("Your password at the proxy. It is stored in the settings file and in http.proxy as plain text."),
        group("SSH"),
        text("SSH client:", SSH_CLIENT, "")
            .help("The SSH program git uses for ssh:// remotes. Apply writes it to core.sshCommand in your global git config. Empty: git's default."),
        button("Browse...", Action::BrowseFile(SSH_CLIENT)),
    ]
}

/// Email (`IDD_SETTINGSMTP`, `SettingSMTP.cpp:36-40`).
fn email() -> Vec<Opt> {
    vec![
        Opt::new(
            "Delivery:",
            Kind::Combo {
                labels: strings(&[
                    "SMTP, directly to destination server",
                    "MAPI",
                    "Use configured server",
                ]),
                values: Some(strings(&["0", "1", "2"])),
            },
            Store::Reg(r"TortoiseProc\SendMail\DeliveryType", "0"),
        )
        .help("How Send Mail sends patches. Use configured server sends through the SMTP server below with git send-email."),
        text("SMTP Server:", r"TortoiseProc\SendMail\Address", "")
            .help("The mail server for Use configured server."),
        number("Port:", r"TortoiseProc\SendMail\Port", "25").help("The mail server's port."),
        // Upstream's edit box is disabled and bound to nothing; this one shows
        // the identity `git send-email` sends from.
        Opt::new("From", Kind::Text, Store::Sender)
            .help("The sender of the mails: your git name and email address."),
        combo_index(
            "Encryption",
            r"TortoiseProc\SendMail\Encryption",
            "0",
            &["none", "STARTTLS", "SSL/TLS"],
        )
        .help("How the connection to the mail server is encrypted."),
        check(
            "SMTP Server requires authentication",
            r"TortoiseProc\SendMail\AuthenticationRequired",
            false,
        )
        .help("Logs in to the mail server with the login below. The password is asked when a mail is sent."),
        group("Credentials"),
        text("Login:", r"TortoiseProc\SendMail\Login", "")
            .help("Your user name at the mail server."),
        note(
            "The password is asked when a mail is sent. KoopaGit does not store it; a git credential helper may.",
        ),
    ]
}

use koopagit_core::blame as blame_keys;

/// TortoiseGitBlame (`IDD_SETTINGSTBLAME`, `SettingsTBlame.cpp:43-54`).
fn blame() -> Vec<Opt> {
    vec![
        group("Colors"),
        color("Recently modified lines", "BlameNewColor", "5308415")
            .help("The background of the newest lines in KoopaGitBlame, in a light theme."),
        color("Older lines", "BlameOldColor", "16777215")
            .help("The background of the oldest lines. Lines in between get a colour between the two."),
        button("Restore Default", Action::RestoreDefaults)
            .help("Sets the two colours back to their defaults."),
        group("Font"),
        text("Font:", "BlameFontName", "Cascadia Code").help("The font of KoopaGitBlame."),
        number("Font size:", "BlameFontSize", "13").help("The size of that font, in pixels."),
        number("Tab size:", "BlameTabSize", "4")
            .help("How many spaces a tab is wide in KoopaGitBlame, from 1 to 64."),
        group("Blame"),
        combo_index(
            "Detect moved or copied lines:",
            blame_keys::KEY_DETECT,
            "0",
            &[
                "Disabled",
                "Within file",
                "From modified files",
                "At file creation",
                "From existing files",
            ],
        )
        .help("Shows the commit that first wrote a moved or copied line, not the one that moved it. The later choices search more files and take longer."),
        note("Number of characters required for moved or copied line detection:"),
        number("Within a file:", blame_keys::KEY_WITHIN_CHARS, "20")
            .help("How many characters a line must have to count as moved within the file."),
        number("Between files:", blame_keys::KEY_FROM_CHARS, "40")
            .help("How many characters a line must have to count as copied from another file."),
        check("Ignore whitespace", blame_keys::KEY_IGNORE_WS, false)
            .help("A change of spaces only does not make a line newer."),
        check(
            "Only consider first parents on blame",
            blame_keys::KEY_FIRST_PARENT,
            false,
        )
        .help("Follows only the first parent of merge commits, so a merged branch shows as its merge commit."),
        group("Log"),
        check(
            "Show complete log",
            r"TortoiseGitBlame\Workspace\ShowCompleteLog",
            true,
        )
        .help("TortoiseGitBlame's log pane lists every commit, not only those in the blame. KoopaGitBlame has no log pane yet."),
        check(
            "Follow renames",
            r"TortoiseGitBlame\Workspace\FollowRenames",
            false,
        )
        .help("TortoiseGitBlame's log pane follows the file across renames. KoopaGitBlame has no log pane yet."),
    ]
}

/// TortoiseGitUDiff (`IDD_SETTINGSUDIFF`, `SettingsTUDiff.cpp:33-49`,
/// `UDiffColors.h`; upstream's system colours become black/white).
fn udiff() -> Vec<Opt> {
    let c = |label: &str, key: &'static str, default: &'static str, help: &'static str| {
        color(label, key, default).help(help)
    };
    vec![
        group("Colors"),
        c(
            "Diff command (foreground)",
            "UDiffForeCommandColor",
            "3548170",
            "The text colour of \"diff --git\" lines. KoopaGitUDiff uses the theme's colours for now.",
        ),
        c(
            "Diff command (background)",
            "UDiffBackCommandColor",
            "16777215",
            "The background of \"diff --git\" lines.",
        ),
        c(
            "Diff position (foreground)",
            "UDiffForePositionColor",
            "255",
            "The text colour of \"@@\" lines, which say where a change is.",
        ),
        c(
            "Diff position (background)",
            "UDiffBackPositionColor",
            "16777215",
            "The background of \"@@\" lines.",
        ),
        c(
            "Diff header (foreground)",
            "UDiffForeHeaderColor",
            "128",
            "The text colour of the \"---\" and \"+++\" lines that name the files.",
        ),
        c(
            "Diff header (background)",
            "UDiffBackHeaderColor",
            "8454143",
            "The background of those header lines.",
        ),
        c(
            "Diff comment (foreground)",
            "UDiffForeCommentColor",
            "32768",
            "The text colour of other lines outside the changes, such as a commit message.",
        ),
        c(
            "Diff comment (background)",
            "UDiffBackCommentColor",
            "16777215",
            "The background of those lines.",
        ),
        c(
            "Diff added lines (foreground)",
            "UDiffForeAddedColor",
            "0",
            "The text colour of added lines.",
        ),
        c(
            "Diff added lines (background)",
            "UDiffBackAddedColor",
            "13434828",
            "The background of added lines.",
        ),
        c(
            "Diff removed lines (foreground)",
            "UDiffForeRemovedColor",
            "0",
            "The text colour of removed lines.",
        ),
        c(
            "Diff removed lines (background)",
            "UDiffBackRemovedColor",
            "14540287",
            "The background of removed lines.",
        ),
        button("Restore Default", Action::RestoreDefaults)
            .help("Sets the colours of this section back to their defaults."),
        group("Font"),
        text("Font:", "UDiffFontName", "Cascadia Code")
            .help("The font of KoopaGitUDiff and the Patch Viewer."),
        number("Font size:", "UDiffFontSize", "13").help("The size of that font, in pixels."),
        number("Tab size:", "UDiffTabSize", "4")
            .help("How many spaces a tab is wide in KoopaGitUDiff, from 1 to 64."),
        note(
            "Note: These settings also apply to the Patch Viewer dialog.\nTo choose the built-in or another program for patch files, go to Diff viewer in this category.",
        ),
    ]
}

/// The value type of an Advanced entry (`SettingsAdvanced.h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdvType {
    /// Shown `true` / `false`, stored `1` / `0`.
    Bool,
    /// Shown and stored as a decimal number.
    Dword,
}

/// One value of the Advanced page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdvEntry {
    pub name: &'static str,
    pub kind: AdvType,
    /// The default (`0` / `1` for a bool).
    pub default: u32,
    /// KoopaGit reads it; the section shows only these, and search lists the
    /// others as not available.
    pub read: bool,
    /// The explanation under the name.
    pub help: &'static str,
}

const fn adv(
    name: &'static str,
    kind: AdvType,
    default: u32,
    read: bool,
    help: &'static str,
) -> AdvEntry {
    AdvEntry {
        name,
        kind,
        default,
        read,
        help,
    }
}

impl AdvEntry {
    /// `value` as the page shows it.
    pub fn show(&self, value: u32) -> String {
        match self.kind {
            AdvType::Bool => (value != 0).to_string(),
            AdvType::Dword => value.to_string(),
        }
    }

    /// Checks an edit as upstream does: `Ok(None)` for an empty text (remove
    /// the value), `Ok(Some(v))` for a valid one, `Err(())` otherwise.
    #[allow(clippy::result_unit_err)]
    pub fn parse(&self, text: &str) -> Result<Option<u32>, ()> {
        if text.is_empty() {
            return Ok(None);
        }
        match self.kind {
            AdvType::Bool => match text {
                "true" => Ok(Some(1)),
                "false" => Ok(Some(0)),
                _ => Err(()),
            },
            AdvType::Dword if text.bytes().all(|b| b.is_ascii_digit()) => {
                text.parse().map(Some).map_err(|_| ())
            }
            AdvType::Dword => Err(()),
        }
    }
}

/// The Advanced page: upstream's fixed set, in upstream's order, with its
/// defaults (`SettingsAdvanced.cpp`). `ShortHashLengthForHyperLinkInLogMessage`
/// defaults to git's short hash length upstream; KoopaGit's reader uses 7.
pub const ADVANCED: &[AdvEntry] = &[
    adv(
        "AutoCompleteMinChars",
        AdvType::Dword,
        3,
        false,
        "In TortoiseGit, how many letters you type before the commit message editor suggests a word. KoopaGit's editor has no auto-completion.",
    ),
    adv(
        "AutocompleteParseMaxSize",
        AdvType::Dword,
        300000,
        false,
        "In TortoiseGit, the largest file, in bytes, read for auto-completion words. KoopaGit's editor has no auto-completion.",
    ),
    adv(
        "AutocompleteParseUnversioned",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, also reads unversioned files for auto-completion words. KoopaGit's editor has no auto-completion.",
    ),
    adv(
        "AutocompleteRemovesExtensions",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, offers file names without their extension as auto-completion words. KoopaGit's editor has no auto-completion.",
    ),
    adv(
        "BlockStatus",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, Explorer waits for the status cache before it draws overlays. KoopaGit has no status cache process.",
    ),
    adv(
        "CacheTrayIcon",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, shows a tray icon for the status cache process. KoopaGit has no status cache process.",
    ),
    adv(
        "CacheSave",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, the status cache saves itself to disk when it stops. KoopaGit has no status cache process.",
    ),
    adv(
        "ConflictDontGuessBranchNames",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, stops guessing branch names for the sides of a conflict. KoopaGit has not built this choice.",
    ),
    adv(
        "CygwinHack",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, works around the paths of Cygwin's git. KoopaGit has no Cygwin workaround.",
    ),
    adv(
        "Debug",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, shows the command line of each dialog it starts, for debugging. KoopaGit has not built this.",
    ),
    adv(
        "DebugOutputString",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, writes debug messages for a debugger. KoopaGit does not use this value.",
    ),
    adv(
        "DialogTitles",
        AdvType::Dword,
        0,
        false,
        "In TortoiseGit, chooses whether window titles start with the path or the action. KoopaGit uses one title order.",
    ),
    adv(
        "DiffSimilarityIndexThreshold",
        AdvType::Dword,
        50,
        false,
        "In TortoiseGit, how similar two files must be, in percent, to count as a rename. KoopaGit leaves this to git's default.",
    ),
    adv(
        "DownloadAnimation",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, shows an animation in the progress dialog during a download. KoopaGit's progress dialog has no animation.",
    ),
    adv(
        "FetchVerbose",
        AdvType::Bool,
        1,
        true,
        "Passes --verbose to git fetch, so the progress dialog lists every ref git checked. On by default.",
    ),
    adv(
        "FullRowSelect",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, selects whole rows in file lists. KoopaGit's lists always select whole rows.",
    ),
    adv(
        "GroupTaskbarIconsPerRepo",
        AdvType::Dword,
        3,
        false,
        "In TortoiseGit, how the Windows taskbar groups its windows by repository. Slint has no API for taskbar grouping.",
    ),
    adv(
        "GroupTaskbarIconsPerRepoOverlay",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, draws a coloured mark per repository on taskbar buttons. Slint has no API for a taskbar overlay.",
    ),
    adv(
        "LogFontForFileListCtrl",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, uses the log message font in file lists. KoopaGit uses the theme's font.",
    ),
    adv(
        "LogFontForLogCtrl",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, uses the log message font in the commit list. KoopaGit uses the theme's font.",
    ),
    adv(
        "LogTooManyItemsThreshold",
        AdvType::Dword,
        1000,
        false,
        "In TortoiseGit, above this number of changed files the Log does not list them at once. KoopaGit has not built this limit.",
    ),
    adv(
        "LogIncludeBoundaryCommits",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, shows the boundary commits of a range in the Log. KoopaGit has not built this.",
    ),
    adv(
        "LogIncludeWorkingTreeChanges",
        AdvType::Bool,
        1,
        true,
        "Shows a line for the uncommitted changes of the working tree at the top of the Log. On by default.",
    ),
    adv(
        "LogShowSuperProjectSubmodulePointer",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, marks the commit the super-project points to in a submodule's Log. KoopaGit has not built this.",
    ),
    adv(
        "MaxRefHistoryItems",
        AdvType::Dword,
        5,
        false,
        "In TortoiseGit, how many recent refs the ref pickers remember. KoopaGit has not built this history.",
    ),
    adv(
        "ModifyExplorerTitle",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, adds the branch to Explorer's window title. KoopaGit does not change the file manager's title.",
    ),
    adv(
        "Msys2Hack",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, works around the paths of MSYS2's git. KoopaGit has no MSYS2 workaround.",
    ),
    adv(
        "NamedRemoteFetchAll",
        AdvType::Bool,
        1,
        true,
        "When you fetch from one named remote, fetches all its branches, and the remote branch field is off. On by default.",
    ),
    adv(
        "NoSortLocalBranchesFirst",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, lists branches in plain order instead of local branches first. KoopaGit has not built this choice.",
    ),
    adv(
        "NumDiffWarning",
        AdvType::Dword,
        10,
        true,
        "When you open more diffs at once than this number (at least 3), KoopaGit asks first. Default 10.",
    ),
    adv(
        "OverlaysCaseSensitive",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, compares paths with regard to case for the overlays. KoopaGit's overlays follow the file system.",
    ),
    adv(
        "ProgressDlgLinesLimit",
        AdvType::Dword,
        50000,
        false,
        "In TortoiseGit, the most lines the progress dialog keeps. KoopaGit has not built this limit.",
    ),
    adv(
        "ReaddUnselectedAddedFilesAfterCommit",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, adds new files you left out of a commit back to the index after it. KoopaGit has not built this.",
    ),
    adv(
        "RefreshFileListAfterResolvingConflict",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, reloads the file list after you resolve a conflict. KoopaGit has not built this choice.",
    ),
    adv(
        "RememberFileListPosition",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, keeps the scroll position of a file list when it reloads. KoopaGit has not built this choice.",
    ),
    adv(
        "SanitizeCommitMsg",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, removes trailing spaces and empty lines from commit messages. KoopaGit has not built this choice.",
    ),
    adv(
        "ScintillaDirect2D",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, draws its text editors with Direct2D. KoopaGit has no Scintilla editors.",
    ),
    adv(
        "ShellMenuAccelerators",
        AdvType::Bool,
        1,
        true,
        "Shows access keys in KoopaGit's top-level entries and submenu name in Explorer's menu. Finder and Nautilus menus have none. On by default.",
    ),
    adv(
        "ShortHashLengthForHyperLinkInLogMessage",
        AdvType::Dword,
        7,
        true,
        "The fewest hex digits a commit hash in a log message needs to become a link. Default 7.",
    ),
    adv(
        "ShowContextMenuIcons",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, shows icons beside its entries in Explorer's menu. KoopaGit's menu entries have no icons.",
    ),
    adv(
        "ShowAppContextMenuIcons",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, shows icons in the context menus of its dialogs. KoopaGit's menus have no icons.",
    ),
    adv(
        "ShowListBackgroundImage",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, draws a faint image behind file lists. KoopaGit's lists have no background image.",
    ),
    adv(
        "ShowListFullPathTooltip",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, shows a file's full path as a tooltip in file lists. KoopaGit has not built this.",
    ),
    adv(
        "SquashDate",
        AdvType::Dword,
        0,
        false,
        "In TortoiseGit, chooses which date a squashed commit gets in a rebase. KoopaGit has not built this choice.",
    ),
    adv(
        "StyleCommitMessages",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, draws *bold*, _underlined_ and similar marks in commit messages. KoopaGit has not built this.",
    ),
    adv(
        "StyleGitOutput",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, colours git's output in the progress dialog. KoopaGit has not built this.",
    ),
    adv(
        "TGitCacheCheckContentMaxSize",
        AdvType::Dword,
        10240,
        false,
        "In TortoiseGit, the largest file, in KB, the status cache compares by content. KoopaGit has no status cache process.",
    ),
    adv(
        "UseCustomWordBreak",
        AdvType::Dword,
        2,
        false,
        "In TortoiseGit, how a double-click selects words in its editors. KoopaGit has no Scintilla editors.",
    ),
    adv(
        "UseLibgit2",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, uses libgit2 for some commands. KoopaGit uses gix and the git program instead.",
    ),
    adv(
        "VersionCheck",
        AdvType::Bool,
        1,
        false,
        "In TortoiseGit, checks for a newer version every week. KoopaGit has no update server.",
    ),
    adv(
        "VersionCheckPreview",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, also offers preview releases in the update check. KoopaGit has no update server.",
    ),
    adv(
        "Win8SpellChecker",
        AdvType::Bool,
        0,
        false,
        "In TortoiseGit, uses the Windows spell checker. KoopaGit has no spell checker.",
    ),
];

/// `COLORREF` (`0x00BBGGRR`) to `#RRGGBB`.
pub fn colorref_to_hex(v: u32) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        v & 0xFF,
        (v >> 8) & 0xFF,
        (v >> 16) & 0xFF
    )
}

/// `#RRGGBB` (or `RRGGBB`) to `COLORREF`.
pub fn hex_to_colorref(s: &str) -> Option<u32> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    let (r, g, b) = (v >> 16, (v >> 8) & 0xFF, v & 0xFF);
    Some(r | (g << 8) | (b << 16))
}

/// `TG\Diff` style value split by the `#` rule (`SettingsProgsDiff.h:58`):
/// `(external, path)`.
pub fn split_prog(value: &str) -> (bool, String) {
    let external = !value.is_empty() && !value.starts_with('#');
    (external, value.trim_start_matches('#').to_owned())
}

/// Inverse of [`split_prog`]: the built-in choice keeps the path behind `#`.
pub fn join_prog(external: bool, path: &str) -> String {
    match (external, path.is_empty()) {
        (_, true) => String::new(),
        (true, false) => path.to_owned(),
        (false, false) => format!("#{path}"),
    }
}

/// `MergeBlockTrustBehavior`: 0 none, 1 block, 2 block + trust.
pub fn block_trust(value: u32) -> (bool, bool) {
    (value >= 1, value >= 2)
}

pub fn block_trust_value(block: bool, trust: bool) -> u32 {
    match (block, trust) {
        (false, _) => 0,
        (true, false) => 1,
        (true, true) => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_page_follows_idd_settingsmtp() {
        let opts = email();
        let labels: Vec<&str> = opts.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(
            labels[..8],
            [
                "Delivery:",
                "SMTP Server:",
                "Port:",
                "From",
                "Encryption",
                "SMTP Server requires authentication",
                "Credentials",
                "Login:",
            ]
        );
        assert_eq!(opts[3].store, Store::Sender);
        assert_eq!(opts[6].kind, Kind::Group);
        assert_eq!(
            opts[7].store,
            Store::Reg(r"TortoiseProc\SendMail\Login", "")
        );
        assert!(!labels.iter().any(|l| l.contains("sendemail.smtpPass")));
    }

    #[test]
    fn context_menu_page_has_no_drag_menu_option() {
        let p = pages(&Env::default());
        let look = p.iter().find(|p| p.id == "look").unwrap();
        let options = format!("{:?}", look.options);
        assert!(options.contains("NoContextPaths"), "{options}");
        // Nothing reads it: KoopaGit has no right-drag menu.
        assert!(!options.contains("EnableDragContextMenu"), "{options}");
    }

    fn envs() -> Vec<Env> {
        let mut v = Vec::new();
        for in_repo in [false, true] {
            for is_windows in [false, true] {
                v.push(Env {
                    in_repo,
                    is_windows,
                    xdg_config_exists: true,
                    ..Default::default()
                });
            }
        }
        v
    }

    #[test]
    fn sections_follow_the_categories() {
        let ids = |in_repo| -> Vec<&str> {
            pages(&Env {
                in_repo,
                ..Default::default()
            })
            .iter()
            .map(|p| p.id)
            .collect()
        };
        assert_eq!(
            ids(true),
            [
                "main",
                "gitexe",
                "color1",
                "alternativeeditor",
                "look",
                "overlay",
                "dialog",
                "avatars",
                "describe",
                "color2",
                "revgraph",
                "commitdlg",
                "dialog3",
                "diff",
                "merge",
                "udiff",
                "blame",
                "gitconfig",
                "gitremote",
                "hooks",
                "bugtraqconfig",
                "proxy",
                "smtp",
                "dialog2",
                "save",
                "actionlog",
                "advanced",
            ]
        );
        let outside = ids(false);
        assert!(!outside.contains(&"gitremote") && !outside.contains(&"bugtraqconfig"));
        assert_eq!(categories().len(), 11);
        for env in envs() {
            let p = pages(&env);
            let mut seen = std::collections::HashSet::new();
            for s in &p {
                assert!(s.category < categories().len(), "{}", s.id);
                for id in std::iter::once(&s.id).chain(s.aliases) {
                    assert!(seen.insert(*id), "{id} twice");
                }
            }
            // Sections are grouped by category, in category order.
            assert!(p.windows(2).all(|w| w[0].category <= w[1].category));
            for c in 0..categories().len() {
                let sections: Vec<&Page> = p.iter().filter(|s| s.category == c).collect();
                assert!(!sections.is_empty(), "{}", categories()[c].label);
                let config = sections.iter().filter(|s| s.config_source.is_some());
                assert!(config.count() <= 1, "{}", categories()[c].label);
                let side = sections
                    .iter()
                    .filter(|s| matches!(s.special, Special::Remote | Special::Hooks));
                assert!(side.count() <= 1, "{}", categories()[c].label);
            }
        }
    }

    #[test]
    fn default_page_maps_upstream_ids() {
        let open = |requested: Option<&str>, in_repo: bool| {
            let p = pages(&Env {
                in_repo,
                ..Default::default()
            });
            p[default_page(&p, requested, in_repo)].id
        };
        for in_repo in [false, true] {
            for (id, want) in [
                ("main", "main"),
                ("look", "look"),
                ("extmenu", "look"),
                ("dialog", "dialog"),
                ("dialog2", "dialog2"),
                ("dialog3", "dialog3"),
                ("color1", "color1"),
                ("color2", "color2"),
                ("color3", "color2"),
                ("alternativeeditor", "alternativeeditor"),
                ("gitconfig", "gitconfig"),
                ("gitcredential", "gitconfig"),
                ("hooks", "hooks"),
                ("overlay", "overlay"),
                ("overlays", "overlay"),
                ("proxy", "proxy"),
                ("smtp", "smtp"),
                ("diff", "diff"),
                ("merge", "merge"),
                ("save", "save"),
                ("blame", "blame"),
                ("udiff", "udiff"),
                ("advanced", "advanced"),
                ("gitexe", "gitexe"),
                ("avatars", "avatars"),
                ("describe", "describe"),
                ("revgraph", "revgraph"),
                ("commitdlg", "commitdlg"),
                ("actionlog", "actionlog"),
            ] {
                assert_eq!(open(Some(id), in_repo), want, "{id} {in_repo}");
            }
        }
        assert_eq!(open(Some("gitremote"), true), "gitremote");
        assert_eq!(open(Some("bugtraqconfig"), true), "bugtraqconfig");
        assert_eq!(open(Some("bugtraq"), true), "bugtraqconfig");
        assert_eq!(open(Some("bugtraq"), false), "hooks");
        // Outside a repository, Remotes and Issue tracker are not built.
        assert_eq!(open(Some("gitremote"), false), "main");
        assert_eq!(open(Some("bugtraqconfig"), false), "main");
        assert_eq!(open(None, true), "gitconfig");
        assert_eq!(open(None, false), "main");
        assert_eq!(open(Some("nope"), true), "gitconfig");
        assert_eq!(open(Some("nope"), false), "main");
    }

    /// Every `(key, label)` pair the pages saved before #204 (in a
    /// repository, outside Windows), taken from `main` before the change.
    const SAVED_BEFORE: &[(&str, &str)] = &[
        ("LanguageID", "Language:"),
        ("KoopaGitTheme", "Theme:"),
        (
            "VersionCheck",
            "Automatically check for newer versions every week",
        ),
        ("MSysGit", "Git.exe Path:"),
        ("MSysGitExtra", "Extra PATH:"),
        (
            "HideMenusForUnversionedItems",
            "Hide Menus for unversioned paths",
        ),
        (
            "NoContextPaths",
            "Do not show the context menu for the following paths:",
        ),
        (
            "LogDialog\\NumberOfLogsScale",
            "Default limitation of log messages:",
        ),
        ("LogDialog\\NumberOfLogs", "N:"),
        ("LogFontName", "Font for log messages:"),
        ("LogFontSize", "Font size:"),
        ("LogDateFormat", "Short date/time format in log messages"),
        ("RelativeTimes", "Relative Times in log"),
        ("AsteriskLogPrefix", "Show asterisk log prefix"),
        ("UseSystemLocaleForDates", "Use system locale for date/time"),
        (
            "DiffByDoubleClickInLog",
            "Can double-click in log list to compare with previous revision",
        ),
        ("AbbreviateRenamings", "Abbreviate renamings"),
        ("SymbolizeRefNames", "Symbolize ref names"),
        ("EnableGravatar", "Enable Gravatar"),
        ("GravatarUrl", "Gravatar URL:"),
        (
            "DrawTagsBranchesOnRightSide",
            "Draw tag/branch labels on right side",
        ),
        (
            "FullCommitMessageOnLogLine",
            "Display subject and body of commit messages",
        ),
        ("ShowBranchRevisionNumber", "Display branch revision number"),
        ("ShowDescribe", "Show describe in log"),
        ("DescribeStrategy", "Describe Strategy"),
        ("DescribeAbbreviatedSize", "Abbreviated size"),
        ("DescribeAlwaysLong", "Always show long format"),
        ("DescribeOnlyFollowFirstParent", "Only follow first parent"),
        ("AutoCloseGitProgress", "Autoclose Git.exe dialog:"),
        ("RevertWithRecycleBin", "Use recycle bin when reverting"),
        ("ConfirmKillProcess", "Confirm to kill running git process"),
        (
            "SyncDialogRandomPos",
            "Randomize Sync Dialog startup position",
        ),
        (
            "RefCompareHideUnchanged",
            "Hide unchanged refs in Ref Compare List",
        ),
        (
            "ShowGitexeTimings",
            "Show git.exe execution timings and timestamp",
        ),
        ("SortTagsReversed", "Sort tag list in reversed order"),
        ("NoSounds", "Disable sounds"),
        (
            "BranchesIncludeFetchHead",
            "Include FETCH_HEAD in branch selection boxes",
        ),
        ("UseMailmap", "Use .mailmap"),
        (
            "Autocompletion",
            "Use auto-completion of file paths and keywords",
        ),
        (
            "AutocompleteParseTimeout",
            "Timeout in seconds to stop the auto-completion parsing",
        ),
        (
            "MaxHistoryItems",
            "Max. items to keep in the log message history",
        ),
        ("SelectFilesForCommit", "Select items automatically"),
        (
            "AutoselectMissingFiles",
            "Do not auto-select \"missing\" files (deleted, but unstaged)",
        ),
        (
            "StripCommentedLines",
            "Strip lines starting with \"#\" in commit message",
        ),
        ("tgit.projectlanguage", "Language:"),
        (
            "tgit.logminsize",
            "Minimum number of chars for a commit message: Limit:",
        ),
        (
            "tgit.logwidthmarker",
            "Char position where to show a border line in commit text boxes: Border:",
        ),
        (
            "tgit.warnnosignedoffby",
            "Warn on missing Signed-Off-By on commit",
        ),
        ("tgit.icon", "Overlay Icon:"),
        ("Colors\\Conflict", "possible or real conflict/obstructed"),
        ("Colors\\Added", "added files"),
        ("Colors\\Deleted", "missing/deleted/replaced"),
        ("Colors\\Merged", "merged"),
        ("Colors\\Modified", "modified/copied"),
        ("Colors\\Renamed", "renamed"),
        ("Colors\\NoteNode", "Note node"),
        ("Colors\\OtherRef", "Unknown ref-types"),
        (
            "TortoiseProc\\Graph\\RevGraphUseLocalForCur",
            "Use local branch color for current branch",
        ),
        ("DarkTheme", "Dark theme"),
        ("Colors\\CurrentBranch", "Current Branch"),
        ("Colors\\LocalBranch", "Local Branch"),
        ("Colors\\RemoteBranch", "Remote Branch"),
        ("Colors\\Tag", "Tag"),
        ("Colors\\FilterMatch", "Filter match"),
        ("Colors\\BranchLine1", "LINE1"),
        ("Colors\\BranchLine2", "LINE2"),
        ("Colors\\BranchLine3", "LINE3"),
        ("Colors\\BranchLine4", "LINE4"),
        ("Colors\\BranchLine5", "LINE5"),
        ("Colors\\BranchLine6", "LINE6"),
        ("Colors\\BranchLine7", "LINE7"),
        ("Colors\\BranchLine8", "LINE8"),
        ("TortoiseProc\\Graph\\LogLineWidth", "Line width"),
        ("TortoiseProc\\Graph\\LogNodeSize", "Node size"),
        ("AlternativeEditor", ""),
        ("AlternativeEditor", ""),
        ("user.name", "Name:"),
        ("user.email", "Email:"),
        ("user.signingkey", "Signing key ID:"),
        ("core.autocrlf", "AutoCrLf:"),
        ("core.safecrlf", "SafeCrLf:"),
        ("core.quotepath", "QuotePath"),
        ("fetch.prune", "Prune"),
        ("bugtraq.url", "bugtraq.url"),
        ("bugtraq.warnifnoissue", "bugtraq.warningifnoissue"),
        ("bugtraq.message", "bugtraq.message"),
        ("bugtraq.append", "bugtraq.append"),
        ("bugtraq.label", "bugtraq.label"),
        ("bugtraq.number", "bugtraq.number"),
        ("bugtraq.logregex", "bugtraq.logregex"),
        ("bugtraq.provideruuid", "Provider uuid win32:"),
        ("bugtraq.provideruuid64", "Provider uuid x64:"),
        ("bugtraq.providerparams", "Provider parameters:"),
        (
            "UnversionedAsModified",
            "Unversioned files mark parent folder as modified",
        ),
        (
            "TGitCacheRecurseSubmodules",
            "Show status of subrepositories in parent folders",
        ),
        ("CacheType", ""),
        ("OverlayExcludeList", "Exclude paths:"),
        ("OverlayIncludeList", "Include paths:"),
        ("ShowExcludedAsNormal", "Show excluded folders as normal"),
        ("ShowIgnoredOverlay", "Ignored"),
        ("ShowUnversionedOverlay", "Unversioned"),
        (
            "Git\\Servers\\global\\http-proxy-enabled",
            "Enable Proxy Server",
        ),
        ("Git\\Servers\\global\\http-proxy-host", "Server address:"),
        ("Git\\Servers\\global\\http-proxy-port", "Port:"),
        ("Git\\Servers\\global\\http-proxy-username", "Username:"),
        ("Git\\Servers\\global\\http-proxy-password", "Password:"),
        ("SSH", "SSH client:"),
        ("TortoiseProc\\SendMail\\DeliveryType", "Delivery:"),
        ("TortoiseProc\\SendMail\\Address", "SMTP Server:"),
        ("TortoiseProc\\SendMail\\Port", "Port:"),
        ("TortoiseProc\\SendMail\\Encryption", "Encryption"),
        (
            "TortoiseProc\\SendMail\\AuthenticationRequired",
            "SMTP Server requires authentication",
        ),
        ("TortoiseProc\\SendMail\\Login", "Login:"),
        ("Diff", ""),
        ("Diff", ""),
        ("DiffViewer", ""),
        ("DiffViewer", ""),
        ("TortoiseGitMerge\\LogFontName", "Font:"),
        ("TortoiseGitMerge\\LogFontSize", "Font size:"),
        ("TortoiseGitMerge\\TabSize", "Tab size:"),
        ("Merge", ""),
        ("Merge", ""),
        ("MaxLinesInLogfile", "Max. lines in action log"),
        ("BlameNewColor", "Recently modified lines"),
        ("BlameOldColor", "Older lines"),
        ("BlameFontName", "Font:"),
        ("BlameFontSize", "Font size:"),
        ("BlameTabSize", "Tab size:"),
        (
            "TortoiseGitBlame\\Workspace\\DetectMovedOrCopiedLines",
            "Detect moved or copied lines:",
        ),
        (
            "TortoiseGitBlame\\Workspace\\DetectMovedOrCopiedLinesNumCharactersWithinFile",
            "Within a file:",
        ),
        (
            "TortoiseGitBlame\\Workspace\\DetectMovedOrCopiedLinesNumCharactersFromFiles",
            "Between files:",
        ),
        (
            "TortoiseGitBlame\\Workspace\\IgnoreWhitespace",
            "Ignore whitespace",
        ),
        (
            "TortoiseGitBlame\\Workspace\\OnlyFirstParent",
            "Only consider first parents on blame",
        ),
        (
            "TortoiseGitBlame\\Workspace\\ShowCompleteLog",
            "Show complete log",
        ),
        (
            "TortoiseGitBlame\\Workspace\\FollowRenames",
            "Follow renames",
        ),
        ("UDiffForeCommandColor", "Diff command (foreground)"),
        ("UDiffBackCommandColor", "Diff command (background)"),
        ("UDiffForePositionColor", "Diff position (foreground)"),
        ("UDiffBackPositionColor", "Diff position (background)"),
        ("UDiffForeHeaderColor", "Diff header (foreground)"),
        ("UDiffBackHeaderColor", "Diff header (background)"),
        ("UDiffForeCommentColor", "Diff comment (foreground)"),
        ("UDiffBackCommentColor", "Diff comment (background)"),
        ("UDiffForeAddedColor", "Diff added lines (foreground)"),
        ("UDiffBackAddedColor", "Diff added lines (background)"),
        ("UDiffForeRemovedColor", "Diff removed lines (foreground)"),
        ("UDiffBackRemovedColor", "Diff removed lines (background)"),
        ("UDiffFontName", "Font:"),
        ("UDiffFontSize", "Font size:"),
        ("UDiffTabSize", "Tab size:"),
    ];

    /// Every `(key, label)` pair a page gained after #204.
    const ADDED_SINCE: &[(&str, &str)] =
        &[(r"TortoiseGitMerge\Collapsed", "Collapse unchanged lines")];

    #[test]
    fn nothing_is_lost() {
        let p = pages(&Env {
            in_repo: true,
            ..Default::default()
        });
        let saved: Vec<(&str, &str)> = p
            .iter()
            .flat_map(|s| &s.options)
            .filter_map(|o| match &o.store {
                Store::Reg(k, _) | Store::Git(k) | Store::ProgMode(k) | Store::ProgPath(k) => {
                    Some((*k, o.label.as_str()))
                }
                _ => None,
            })
            .collect();
        for pair in SAVED_BEFORE.iter().chain(ADDED_SINCE) {
            assert!(saved.contains(pair), "{pair:?} is no longer saved");
        }
        assert_eq!(saved.len(), SAVED_BEFORE.len() + ADDED_SINCE.len());
    }

    #[test]
    fn every_setting_is_explained() {
        for env in envs() {
            for s in pages(&env) {
                for o in &s.options {
                    let label = format!("{} › {}", s.id, o.label);
                    assert!(o.help.chars().count() <= 200, "{label}: too long");
                    if o.settable() || o.unavailable {
                        assert!(!o.help.is_empty(), "{label}: no help");
                    }
                }
            }
        }
        for r in REMOVED_PAGES {
            let n = r.help.chars().count();
            assert!(n > 0 && n <= 200, "{}: {n} characters", r.label);
        }
        for e in ADVANCED {
            let n = e.help.chars().count();
            assert!(n > 0 && n <= 200, "{}: {n} characters", e.name);
        }
    }

    #[test]
    fn sections_that_need_it_are_described() {
        let env = Env {
            in_repo: true,
            ..Env::default()
        };
        let all = pages(&env);
        let desc = |id: &str| all.iter().find(|p| p.id == id).unwrap().description;
        assert_eq!(desc("look"), CONTEXT_MENU_DESCRIPTION);
        assert_eq!(
            desc("overlay"),
            "The small status icons the file manager draws on files and folders in a repository."
        );
        assert_eq!(desc("dialog3"), CONFIG_LEVELS);
        assert_eq!(desc("bugtraqconfig"), CONFIG_LEVELS);
        assert_eq!(desc("gitconfig"), CONFIG_LEVELS_NO_PROJECT);
        assert!(!desc("gitconfig").contains(".tgitconfig"));
        assert!(desc("hooks").starts_with("A hook runs a command of yours"));
        assert_eq!(
            desc("advanced"),
            "Only change these values if you know what you are doing."
        );
    }

    #[test]
    fn colorref_round_trip() {
        assert_eq!(colorref_to_hex(255), "#FF0000");
        assert_eq!(colorref_to_hex(11197951), "#FFDDAA");
        assert_eq!(hex_to_colorref("#FFDDAA"), Some(11197951));
        assert_eq!(hex_to_colorref("00ff00"), Some(65280));
        assert_eq!(hex_to_colorref("nope"), None);
    }

    #[test]
    fn diff_viewer_page_has_the_tab_size() {
        let opts = diff_viewer();
        let at = opts
            .iter()
            .position(|o| o.store == Store::Reg(r"TortoiseGitMerge\TabSize", "4"))
            .expect("TortoiseGitMerge\\TabSize on the Diff Viewer page");
        assert_eq!(opts[at].label, "Tab size:");
        assert_eq!(opts[at].kind, Kind::Number);
        assert_eq!(opts[at - 1].label, "Font size:");
    }

    #[test]
    fn diff_viewer_page_has_the_collapse_option() {
        let opts = diff_viewer();
        let at = opts
            .iter()
            .position(|o| o.label == "Collapse unchanged lines")
            .expect("the Collapse option on the Diff viewer page");
        assert_eq!(opts[at].kind, Kind::Check);
        assert_eq!(
            opts[at].store,
            Store::Reg(r"TortoiseGitMerge\Collapsed", "1")
        );
        assert_eq!(opts[at - 1].label, "View");
        assert_eq!(opts[at - 1].kind, Kind::Group);
        assert_eq!(opts[at - 2].label, "Tab size:");
    }

    #[test]
    fn prog_and_block_trust_rules() {
        assert_eq!(split_prog(""), (false, String::new()));
        assert_eq!(
            split_prog("#/usr/bin/meld"),
            (false, "/usr/bin/meld".into())
        );
        assert_eq!(
            split_prog("meld %base %mine"),
            (true, "meld %base %mine".into())
        );
        assert_eq!(join_prog(false, "meld"), "#meld");
        assert_eq!(join_prog(true, "meld"), "meld");
        assert_eq!(join_prog(true, ""), "");
        assert_eq!(block_trust(2), (true, true));
        assert_eq!(block_trust_value(false, true), 0);
        assert_eq!(block_trust_value(true, false), 1);
    }
}
