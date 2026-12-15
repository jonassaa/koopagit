//! `/command:welcome`: the landing page with the recently opened repositories
//! (docs/divergences.md, "Landing page"). TortoiseGit has none.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use koopagit_core::Repo;
use koopagit_core::launcher::Invocation;
use koopagit_core::recent::{self, Entry};
use koopagit_core::settings::Settings;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::{DialogResult, RecentRow, WelcomeDialog, msgbox};

/// The bold name and the full path of one entry. A path with no folder name
/// (a root) shows the full path on both lines.
fn row(path: &Path) -> (String, String) {
    let full = path.display().to_string();
    let name = path
        .file_name()
        .map_or_else(|| full.clone(), |n| n.to_string_lossy().into_owned());
    (name, full)
}

/// When an entry was last opened, as words relative to `secs` seconds ago
/// (the table in the spec, point 7). A time in the future is `Just now`.
fn opened_words(secs: i64) -> String {
    const MIN: i64 = 60;
    const HOUR: i64 = 60 * MIN;
    const DAY: i64 = 24 * HOUR;
    let plural = |n: i64, unit: &str| {
        if n == 1 {
            format!("1 {unit} ago")
        } else {
            format!("{n} {unit}s ago")
        }
    };
    match secs {
        i64::MIN..MIN => "Just now".to_owned(),
        MIN..HOUR => plural(secs / MIN, "minute"),
        HOUR..DAY => plural(secs / HOUR, "hour"),
        DAY..172_800 => "Yesterday".to_owned(),
        172_800..604_800 => format!("{} days ago", secs / DAY),
        604_800..1_209_600 => "Last week".to_owned(),
        1_209_600..2_592_000 => format!("{} weeks ago", secs / 604_800),
        2_592_000..5_184_000 => "Last month".to_owned(),
        5_184_000..31_536_000 => format!("{} months ago", secs / DAY / 30),
        31_536_000..63_072_000 => "Last year".to_owned(),
        _ => format!("{} years ago", secs / DAY / 365),
    }
}

/// What the branch label of the entry at `path` shows: the branch name and
/// `false`, or the first 7 characters of the commit id and `true` for a
/// detached HEAD. `None` when no repository opens there or HEAD cannot be read.
fn head_label(path: &Path) -> Option<(String, bool)> {
    let repo = Repo::discover_including_bare(path).ok()?;
    match repo.current_branch().ok()? {
        Some(branch) => Some((branch, false)),
        None => {
            let id = repo.head_id().ok()??;
            Some((id.chars().take(7).collect(), true))
        }
    }
}

/// The file manager the first-launch hint names.
fn file_manager() -> &'static str {
    if cfg!(target_os = "macos") {
        "Finder"
    } else if cfg!(windows) {
        "Explorer"
    } else {
        "Files"
    }
}

/// The selected row after row `removed` went, with `len` rows left: the entry
/// that took its place, the new last entry, or -1 with none.
fn selection_after_removal(selected: i32, removed: i32, len: usize) -> i32 {
    let last = i32::try_from(len).unwrap_or(i32::MAX) - 1;
    if selected > removed {
        (selected - 1).min(last)
    } else {
        selected.min(last)
    }
}

/// One entry the page shows: what the list stores and the label read when
/// the page opened.
struct Item {
    entry: Entry,
    label: Option<(String, bool)>,
}

/// The settings and the entries the page shows, in the order of its rows.
struct State {
    settings: Settings,
    items: Vec<Item>,
    /// The moment the page opened, in seconds since 1970.
    now: i64,
}

impl State {
    fn path(&self, i: i32) -> Option<PathBuf> {
        let i = usize::try_from(i).ok()?;
        self.items.get(i).map(|item| item.entry.path.clone())
    }

    /// Saves the list; a failed save is reported on stderr only.
    fn save(&mut self) {
        if let Err(e) = self.settings.save() {
            eprintln!("koopagit: could not save the recent repositories: {e}");
        }
    }

    /// Takes `path` out of the list as it is on disk now, since a launcher
    /// may have recorded a repository while the page was open, and saves it.
    /// The page keeps the labels it read and does not read them again.
    fn remove(&mut self, path: &Path) {
        if let Err(e) = self.settings.reload_prefix(recent::KEY) {
            eprintln!("koopagit: could not read the recent repositories: {e}");
        }
        if recent::remove(&mut self.settings, path) {
            self.save();
        }
        self.items.retain(|item| item.entry.path != path);
    }

    /// Shows the kept entries.
    fn show(&self, dlg: &WelcomeDialog) {
        let rows: Vec<RecentRow> = self
            .items
            .iter()
            .map(|item| {
                let (name, path) = row(&item.entry.path);
                let (branch, detached) = item.label.clone().unwrap_or_default();
                RecentRow {
                    name: name.into(),
                    path: path.into(),
                    branch: branch.into(),
                    detached,
                    opened: item
                        .entry
                        .opened
                        .map_or_else(String::new, |t| opened_words(self.now.saturating_sub(t)))
                        .into(),
                }
            })
            .collect();
        dlg.set_rows(ModelRc::new(VecModel::from(rows)));
    }
}

/// Opens the Log of `path` in its own launcher process.
fn open_log(path: &Path) {
    crate::spawn_launcher(&Invocation::new("log").with("path", path.as_os_str()));
}

/// Shows the landing page. Always exits with 0.
pub fn run(mut settings: Settings) -> DialogResult<i32> {
    let dlg = WelcomeDialog::new()?;
    dlg.set_show_finder_note(cfg!(target_os = "macos"));
    dlg.set_version(env!("CARGO_PKG_VERSION").into());
    dlg.set_file_manager(file_manager().into());
    let pruned = recent::prune(&mut settings, Path::is_dir);
    let items = recent::entries(&settings)
        .into_iter()
        .map(|entry| Item {
            label: head_label(&entry.path),
            entry,
        })
        .collect();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    let state = Rc::new(RefCell::new(State {
        settings,
        items,
        now,
    }));
    if pruned {
        state.borrow_mut().save();
    }
    state.borrow().show(&dlg);
    // The first entry is selected when the page opens.
    dlg.set_selected(if state.borrow().items.is_empty() {
        -1
    } else {
        0
    });
    {
        let weak = dlg.as_weak();
        let state = state.clone();
        dlg.on_open(move |i| {
            let Some(dlg) = weak.upgrade() else { return };
            let mut st = state.borrow_mut();
            let Some(path) = st.path(i) else {
                return;
            };
            if path.is_dir() {
                open_log(&path);
                let _ = dlg.hide();
                return;
            }
            // The folder went away while the page was open.
            st.remove(&path);
            st.show(&dlg);
            dlg.set_selected(selection_after_removal(
                dlg.get_selected(),
                i,
                st.items.len(),
            ));
            let text = format!("The folder {} no longer exists.", path.display());
            msgbox::ask_async("KoopaGit", &text, &["OK"], |_| {});
        });
    }
    {
        let weak = dlg.as_weak();
        let state = state.clone();
        dlg.on_remove(move |i| {
            let Some(dlg) = weak.upgrade() else { return };
            let mut st = state.borrow_mut();
            let Some(path) = st.path(i) else {
                return;
            };
            st.remove(&path);
            st.show(&dlg);
            dlg.set_selected(selection_after_removal(
                dlg.get_selected(),
                i,
                st.items.len(),
            ));
        });
    }
    {
        let weak = dlg.as_weak();
        dlg.on_open_repository(move || {
            let Some(dlg) = weak.upgrade() else { return };
            let Some(folder) = crate::pick::folder("Open repository", None) else {
                return;
            };
            match Repo::discover_including_bare(&folder) {
                Ok(repo) => {
                    open_log(repo.workdir());
                    let _ = dlg.hide();
                }
                Err(_) => msgbox::ask_async(
                    "KoopaGit",
                    "No valid git repository found.",
                    &["OK"],
                    |_| {},
                ),
            }
        });
    }
    dlg.on_settings(|| crate::spawn_launcher(&Invocation::new("settings")));
    {
        let weak = dlg.as_weak();
        dlg.on_close_window(move || {
            if let Some(dlg) = weak.upgrade() {
                let _ = dlg.hide();
            }
        });
    }
    crate::window::prepare(&dlg);
    dlg.run()?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use koopagit_core::git_cli::Git;

    #[test]
    fn an_entry_shows_the_folder_name_then_the_full_path() {
        assert_eq!(
            row(Path::new("/home/a/repo")),
            ("repo".to_owned(), "/home/a/repo".to_owned())
        );
    }

    #[test]
    fn a_root_shows_the_full_path_twice() {
        assert_eq!(row(Path::new("/")), ("/".to_owned(), "/".to_owned()));
    }

    #[test]
    fn last_opened_words_change_at_each_boundary() {
        let cases: [(i64, &str); 26] = [
            (-5, "Just now"),
            (0, "Just now"),
            (59, "Just now"),
            (60, "1 minute ago"),
            (119, "1 minute ago"),
            (120, "2 minutes ago"),
            (3_599, "59 minutes ago"),
            (3_600, "1 hour ago"),
            (7_200, "2 hours ago"),
            (86_399, "23 hours ago"),
            (86_400, "Yesterday"),
            (172_799, "Yesterday"),
            (172_800, "2 days ago"),
            (604_799, "6 days ago"),
            (604_800, "Last week"),
            (1_209_599, "Last week"),
            (1_209_600, "2 weeks ago"),
            (2_591_999, "4 weeks ago"),
            (2_592_000, "Last month"),
            (5_183_999, "Last month"),
            (5_184_000, "2 months ago"),
            (31_535_999, "12 months ago"),
            (31_536_000, "Last year"),
            (63_071_999, "Last year"),
            (63_072_000, "2 years ago"),
            (i64::MAX, "292471208677 years ago"),
        ];
        for (secs, words) in cases {
            assert_eq!(opened_words(secs), words, "{secs} seconds");
        }
    }

    fn git(dir: &Path, args: &[&str]) {
        Git::new(dir).run(args).unwrap();
    }

    #[test]
    fn the_label_is_the_branch_then_the_short_commit_id_when_detached() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        git(d, &["init", "-q", "-b", "main"]);
        // An unborn branch shows its name.
        assert_eq!(head_label(d), Some(("main".to_owned(), false)));
        git(d, &["config", "user.name", "Test"]);
        git(d, &["config", "user.email", "test@example.com"]);
        git(d, &["config", "commit.gpgsign", "false"]);
        std::fs::write(d.join("a.txt"), "a\n").unwrap();
        git(d, &["add", "a.txt"]);
        git(d, &["commit", "-q", "-m", "initial"]);
        assert_eq!(head_label(d), Some(("main".to_owned(), false)));
        git(d, &["checkout", "-q", "--detach"]);
        let id = Git::new(d).run(["rev-parse", "HEAD"]).unwrap();
        let (short, detached) = head_label(d).unwrap();
        assert!(detached);
        assert_eq!(short, id.trim()[..7]);
    }

    #[test]
    fn a_folder_with_no_repository_has_no_label() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(head_label(dir.path()), None);
        assert_eq!(head_label(&dir.path().join("missing")), None);
    }

    #[test]
    fn the_selection_follows_a_removal() {
        // The selected entry goes: the one that took its place, or the last.
        assert_eq!(selection_after_removal(1, 1, 3), 1);
        assert_eq!(selection_after_removal(2, 2, 2), 1);
        assert_eq!(selection_after_removal(0, 0, 0), -1);
        // Another entry goes: the selection keeps its entry.
        assert_eq!(selection_after_removal(2, 0, 2), 1);
        assert_eq!(selection_after_removal(0, 2, 2), 0);
    }
}
