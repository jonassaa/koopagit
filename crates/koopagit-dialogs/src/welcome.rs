//! `/command:welcome`: the landing page with the recently opened repositories
//! (docs/divergences.md, "Landing page"). TortoiseGit has none.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use koopagit_core::Repo;
use koopagit_core::launcher::Invocation;
use koopagit_core::recent;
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

/// The settings and the paths the page shows, in the order of its rows.
struct State {
    settings: Settings,
    paths: Vec<PathBuf>,
}

impl State {
    /// Saves the list; a failed save is reported on stderr only.
    fn save(&mut self) {
        if let Err(e) = self.settings.save() {
            eprintln!("koopagit: could not save the recent repositories: {e}");
        }
    }

    /// Takes `path` out of the list as it is on disk now, since a launcher
    /// may have recorded a repository while the page was open, and saves it.
    fn remove(&mut self, path: &Path) {
        if let Err(e) = self.settings.reload_prefix(recent::KEY) {
            eprintln!("koopagit: could not read the recent repositories: {e}");
        }
        if recent::remove(&mut self.settings, path) {
            self.save();
        }
    }

    /// Reads the list again and shows it.
    fn show(&mut self, dlg: &WelcomeDialog) {
        self.paths = recent::list(&self.settings);
        let rows: Vec<RecentRow> = self
            .paths
            .iter()
            .map(|p| {
                let (name, path) = row(p);
                RecentRow {
                    name: name.into(),
                    path: path.into(),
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
    let pruned = recent::prune(&mut settings, Path::is_dir);
    let state = Rc::new(RefCell::new(State {
        settings,
        paths: Vec::new(),
    }));
    if pruned {
        state.borrow_mut().save();
    }
    state.borrow_mut().show(&dlg);
    {
        let weak = dlg.as_weak();
        let state = state.clone();
        dlg.on_open(move |i| {
            let Some(dlg) = weak.upgrade() else { return };
            let mut st = state.borrow_mut();
            let Some(path) = usize::try_from(i)
                .ok()
                .and_then(|i| st.paths.get(i).cloned())
            else {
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
            let Some(path) = usize::try_from(i)
                .ok()
                .and_then(|i| st.paths.get(i).cloned())
            else {
                return;
            };
            st.remove(&path);
            st.show(&dlg);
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
}
