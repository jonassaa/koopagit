//! The Log window's tabs (#177): one repository view per tab, the tab
//! labels, which launch matches an open tab, and the remembered list. No
//! window and no platform code, so it is tested on its own.

use std::path::{Path, PathBuf};

use koopagit_core::launcher::Invocation;
use koopagit_core::settings::Settings;

/// The settings list that remembers the open tabs: `LogDialog\Tabs\Path<n>`.
const TABS_KEY: &str = r"LogDialog\Tabs";
const TABS_NAME: &str = "Path";

/// One tab of the Log window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogTab {
    /// The repository root (canonical when it could be resolved).
    pub root: PathBuf,
    /// The paths the Log was opened for, absolute; none is the whole
    /// repository.
    pub paths: Vec<PathBuf>,
    /// The command line the tab was opened with.
    pub invocation: Invocation,
    /// The filter text the tab had when a person left it.
    pub filter: String,
    /// The id of the tab's current commit when a person left it (empty for
    /// the working-tree row).
    pub commit: Option<String>,
}

/// `path`, canonical when it can be resolved.
fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_owned())
}

/// The command line without the keys matching ignores.
fn options(invocation: &Invocation) -> Invocation {
    ["path", "pathfile", "bkpath", "wait"]
        .iter()
        .fold(invocation.clone(), |inv, key| inv.without(key))
}

impl LogTab {
    /// A tab on the whole repository at `root`, with no options (a
    /// remembered tab, or one opened with `+`).
    pub fn whole(root: &Path) -> LogTab {
        LogTab::launched(root, &[], Invocation::new("log"))
    }

    /// The tab of a launch: the repository `root`, the launch's absolute
    /// `paths` and its command line.
    pub fn launched(root: &Path, paths: &[PathBuf], invocation: Invocation) -> LogTab {
        let root = canonical(root);
        LogTab {
            paths: paths
                .iter()
                .map(|p| canonical(p))
                .filter(|p| *p != root)
                .collect(),
            root,
            invocation,
            filter: String::new(),
            commit: None,
        }
    }

    /// The tab's label: the repository folder's name, then the one path in
    /// the repository or the number of paths.
    pub fn label(&self) -> String {
        let name = self.root.file_name().map_or_else(
            || self.root.to_string_lossy().into_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        match self.paths.as_slice() {
            [] => name,
            [one] => {
                let rel = one.strip_prefix(&self.root).unwrap_or(one);
                let rel: Vec<_> = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect();
                format!("{name}: {}", rel.join("/"))
            }
            many => format!("{name}: {} paths", many.len()),
        }
    }

    /// Whether `other` shows exactly what this tab shows: the same root, the
    /// same paths and the same options (`/path`, `/pathfile`, `/bkpath` and
    /// `/wait` aside).
    pub fn matches(&self, other: &LogTab) -> bool {
        self.root == other.root
            && self.paths == other.paths
            && options(&self.invocation) == options(&other.invocation)
    }
}

/// The index of the tab in `tabs` that matches `tab`.
pub fn find(tabs: &[LogTab], tab: &LogTab) -> Option<usize> {
    tabs.iter().position(|t| t.matches(tab))
}

/// The remembered repository roots, in tab order.
pub fn read_remembered(settings: &Settings) -> Vec<PathBuf> {
    settings
        .history(TABS_KEY, TABS_NAME)
        .into_iter()
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .collect()
}

/// Remembers the roots of `tabs`, in tab order and each once, in place of
/// every earlier `LogDialog\Tabs\Path<n>` key.
pub fn write_remembered(settings: &mut Settings, tabs: &[LogTab]) {
    let prefix = format!("{TABS_KEY}\\{TABS_NAME}");
    let old: Vec<String> = settings
        .keys()
        .filter(|k| {
            k.strip_prefix(&prefix)
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
        .map(str::to_owned)
        .collect();
    for k in old {
        settings.remove(&k);
    }
    let mut roots: Vec<String> = Vec::new();
    for t in tabs {
        let root = t.root.to_string_lossy().into_owned();
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    settings.set_history(TABS_KEY, TABS_NAME, &roots);
}

/// The tabs to open for the remembered `roots`: a whole-repository tab for
/// each root whose repository `discover` still finds at that same root.
pub fn restore(roots: &[PathBuf], discover: impl Fn(&Path) -> Option<PathBuf>) -> Vec<LogTab> {
    let mut tabs: Vec<LogTab> = Vec::new();
    for root in roots {
        let Some(found) = discover(root) else {
            continue;
        };
        if canonical(&found) != canonical(root) {
            continue;
        }
        let tab = LogTab::whole(root);
        if find(&tabs, &tab).is_none() {
            tabs.push(tab);
        }
    }
    tabs
}

/// The selected tab after the tab at `closed` of `len` tabs closes, while
/// the tab at `selected` was selected, as an index into the shorter list.
/// `None` when no tab is left.
pub fn after_close(len: usize, closed: usize, selected: usize) -> Option<usize> {
    let left = len.checked_sub(1).filter(|&n| n > 0)?;
    Some(if closed < selected {
        selected - 1
    } else if closed == selected {
        closed.min(left - 1)
    } else {
        selected.min(left - 1)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(root: &str, paths: &[&str], inv: Invocation) -> LogTab {
        LogTab::launched(
            Path::new(root),
            &paths.iter().map(PathBuf::from).collect::<Vec<_>>(),
            inv,
        )
    }

    fn log() -> Invocation {
        Invocation::new("log")
    }

    #[test]
    fn labels_name_the_repository_folder_and_the_paths() {
        assert_eq!(
            LogTab::whole(Path::new("/src/koopagit")).label(),
            "koopagit"
        );
        assert_eq!(
            LogTab::whole(Path::new("/srv/site.git")).label(),
            "site.git"
        );
        assert_eq!(
            tab(
                "/src/koopagit",
                &["/src/koopagit/crates/koopagit-core"],
                log()
            )
            .label(),
            "koopagit: crates/koopagit-core"
        );
        assert_eq!(
            tab(
                "/src/koopagit",
                &["/src/koopagit/a", "/src/koopagit/b"],
                log()
            )
            .label(),
            "koopagit: 2 paths"
        );
        // The root given as the path is the whole repository.
        let root = tab("/src/koopagit", &["/src/koopagit"], log());
        assert_eq!(root.label(), "koopagit");
        assert!(root.paths.is_empty());
    }

    #[test]
    fn a_tab_matches_the_same_root_paths_and_options() {
        let whole = LogTab::whole(Path::new("/r/a"));
        // `koopagit log` in the repository: the launcher's `/path` and
        // `/wait` do not count.
        let launch = tab(
            "/r/a",
            &[],
            log()
                .with_paths([PathBuf::from("/r/a")])
                .with_switch("wait"),
        );
        assert!(whole.matches(&launch));
        assert!(
            whole.matches(&tab("/r/a", &[], log().with("bkpath", "/r/a/x"))),
            "/bkpath is ignored"
        );
        assert!(
            !whole.matches(&LogTab::whole(Path::new("/r/b"))),
            "another root"
        );
        assert!(!whole.matches(&tab("/r/a", &["/r/a/src"], log())), "a path");
        assert!(
            !whole.matches(&tab("/r/a", &[], log().with("range", "old..HEAD"))),
            "a /range"
        );
        assert!(!whole.matches(&tab("/r/a", &[], log().with("endrev", "v1"))));
        let file = tab("/r/a", &["/r/a/src"], log());
        assert!(file.matches(&tab("/r/a", &["/r/a/src"], log())));
        assert_eq!(find(&[whole.clone(), file.clone()], &file), Some(1));
        assert_eq!(find(&[whole], &tab("/r/a", &["/r/a/x"], log())), None);
    }

    #[test]
    fn matching_compares_canonical_paths() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().canonicalize().unwrap().join("repo");
        std::fs::create_dir(&real).unwrap();
        #[cfg(unix)]
        {
            let link = dir.path().join("link");
            std::os::unix::fs::symlink(&real, &link).unwrap();
            assert!(LogTab::whole(&real).matches(&LogTab::whole(&link)));
        }
        assert_eq!(LogTab::whole(&real.join(".")).root, real);
    }

    #[test]
    fn the_remembered_list_round_trips_without_old_keys() {
        let mut s = Settings::default();
        let tabs = [
            LogTab::whole(Path::new("/r/a")),
            tab("/r/b", &["/r/b/src"], log().with("range", "x..y")),
            LogTab::whole(Path::new("/r/a")),
            LogTab::whole(Path::new("/r/c")),
        ];
        write_remembered(&mut s, &tabs);
        assert_eq!(
            read_remembered(&s),
            [PathBuf::from("/r/a"), "/r/b".into(), "/r/c".into()],
            "each root once, in tab order, without paths or options"
        );
        assert_eq!(s.get(r"LogDialog\Tabs\Path1"), Some("/r/b"));
        // A gap left by an older writer is removed too.
        s.set(r"LogDialog\Tabs\Path7", "/old");
        write_remembered(&mut s, &tabs[3..]);
        assert_eq!(read_remembered(&s), [PathBuf::from("/r/c")]);
        assert_eq!(s.get(r"LogDialog\Tabs\Path1"), None);
        assert_eq!(s.get(r"LogDialog\Tabs\Path7"), None);
        write_remembered(&mut s, &[]);
        assert!(read_remembered(&s).is_empty());
        assert_eq!(s.count_prefix(r"LogDialog\Tabs"), 0);
    }

    #[test]
    fn restoring_skips_roots_that_are_no_longer_repositories() {
        let roots = [
            PathBuf::from("/r/a"),
            "/r/gone".into(),
            "/r/moved".into(),
            "/r/c".into(),
        ];
        let tabs = restore(&roots, |p| match p.to_str() {
            Some("/r/gone") => None,
            Some("/r/moved") => Some(PathBuf::from("/r")),
            _ => Some(p.to_owned()),
        });
        let got: Vec<&Path> = tabs.iter().map(|t| t.root.as_path()).collect();
        assert_eq!(got, [Path::new("/r/a"), Path::new("/r/c")]);
        assert!(
            tabs.iter()
                .all(|t| t.paths.is_empty() && t.filter.is_empty())
        );
        assert!(tabs[0].matches(&LogTab::whole(Path::new("/r/a"))));
    }

    #[test]
    fn closing_selects_the_right_neighbour_or_the_left_one() {
        // The selected tab in the middle: its right neighbour moves in.
        assert_eq!(after_close(3, 1, 1), Some(1));
        // The selected tab last in the row: the one to its left.
        assert_eq!(after_close(3, 2, 2), Some(1));
        // A tab to the left of the selected one: the selection stays on
        // the same tab, one place to the left.
        assert_eq!(after_close(3, 0, 2), Some(1));
        // A tab to the right: nothing moves.
        assert_eq!(after_close(3, 2, 0), Some(0));
        // The last tab.
        assert_eq!(after_close(1, 0, 0), None);
    }
}
