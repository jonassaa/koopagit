//! The recently opened repositories the landing page lists (`/command:welcome`).
//!
//! A history list in `settings.ini`, like TortoiseGit's `CHistoryCombo` lists:
//! `History\RecentRepositories\path0` is the most recent. Paths compare as
//! exact strings. A second list under the same key, `opened<N>`, holds
//! `<seconds since 1970> <path>` for the paths whose last-recorded time is
//! known. A time is found by its path, never by its position, so a list that
//! an older KoopaGit reordered still shows the right time for each path.

use std::path::{Path, PathBuf};

use crate::settings::Settings;

pub const KEY: &str = r"History\RecentRepositories";
pub const NAME: &str = "path";
/// How many repositories the list keeps.
pub const MAX: usize = 20;

/// The name of the second list: `<seconds since 1970> <path>`.
pub const OPENED: &str = "opened";
/// A path that is first again within this many seconds keeps its stored time.
pub const REFRESH_SECS: i64 = 60;

/// One entry: the path and when it was last recorded (seconds since 1970).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: PathBuf,
    pub opened: Option<i64>,
}

/// Most recent first, without empty values or repeated paths.
pub fn list(settings: &Settings) -> Vec<PathBuf> {
    items(settings).into_iter().map(PathBuf::from).collect()
}

/// Most recent first, each with the time it was last recorded, when known.
pub fn entries(settings: &Settings) -> Vec<Entry> {
    let stored: Vec<(i64, String)> = settings
        .history(KEY, OPENED)
        .into_iter()
        .filter_map(|v| {
            let (secs, path) = v.split_once(' ')?;
            Some((secs.parse().ok()?, path.to_owned()))
        })
        .collect();
    items(settings)
        .into_iter()
        .map(|path| Entry {
            opened: stored.iter().find(|(_, p)| *p == path).map(|(t, _)| *t),
            path: PathBuf::from(path),
        })
        .collect()
}

/// Puts `repo` first with the time `now`. False when nothing changed: the path
/// is already first with a time less than `REFRESH_SECS` older, or it is not UTF-8.
pub fn record(settings: &mut Settings, repo: &Path, now: i64) -> bool {
    let Some(repo) = repo.to_str().filter(|r| !r.is_empty()) else {
        return false;
    };
    let repo = without_verbatim(repo);
    let mut list = entries(settings);
    if let Some(first) = list.first()
        && first.path.to_str() == Some(repo.as_str())
        && first
            .opened
            .is_some_and(|t| now.saturating_sub(t) < REFRESH_SECS)
    {
        return false;
    }
    list.retain(|e| e.path.to_str() != Some(repo.as_str()));
    list.insert(
        0,
        Entry {
            path: PathBuf::from(repo),
            opened: Some(now),
        },
    );
    list.truncate(MAX);
    write(settings, &list);
    true
}

/// Takes `repo` out of the list. False when it was not there.
pub fn remove(settings: &mut Settings, repo: &Path) -> bool {
    let Some(repo) = repo.to_str() else {
        return false;
    };
    let mut list = entries(settings);
    let before = list.len();
    list.retain(|e| e.path.to_str() != Some(repo));
    if list.len() == before {
        return false;
    }
    write(settings, &list);
    true
}

/// Drops every entry for which `exists` is false. False when none was dropped.
pub fn prune(settings: &mut Settings, exists: impl Fn(&Path) -> bool) -> bool {
    let mut list = entries(settings);
    let before = list.len();
    list.retain(|e| exists(&e.path));
    if list.len() == before {
        return false;
    }
    write(settings, &list);
    true
}

/// Writes both lists whole, so no stale `opened<N>` key is left.
fn write(settings: &mut Settings, entries: &[Entry]) {
    let paths: Vec<String> = entries
        .iter()
        .map(|e| e.path.to_string_lossy().into_owned())
        .collect();
    let opened: Vec<String> = entries
        .iter()
        .filter_map(|e| Some(format!("{} {}", e.opened?, e.path.to_string_lossy())))
        .collect();
    settings.set_history(KEY, NAME, &paths);
    settings.set_history(KEY, OPENED, &opened);
}

/// `path` without the `\\?\` prefix that `canonicalize` gives on Windows and
/// people do not write: `\\?\C:\r` is `C:\r`, and `\\?\UNC\s\r` is `\\s\r`.
fn without_verbatim(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{rest}");
    }
    match path.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => rest.to_owned(),
        _ => path.to_owned(),
    }
}

/// The stored paths as strings, most recent first, without empty values or
/// later copies of a path.
fn items(settings: &Settings) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in settings.history(KEY, NAME) {
        if !item.is_empty() && !out.contains(&item) {
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(items: &[&str]) -> Vec<PathBuf> {
        items.iter().map(PathBuf::from).collect()
    }

    /// The items recorded in reverse, so the first is the most recent: item
    /// `i` of `n` was recorded at `1000 + 100 * (n - i)`.
    fn with(items: &[&str]) -> Settings {
        let mut s = Settings::default();
        for (i, item) in items.iter().enumerate().rev() {
            let at = 1000 + 100 * (items.len() - i) as i64;
            assert!(record(&mut s, Path::new(item), at));
        }
        s
    }

    fn times(s: &Settings) -> Vec<(String, Option<i64>)> {
        entries(s)
            .into_iter()
            .map(|e| (e.path.to_string_lossy().into_owned(), e.opened))
            .collect()
    }

    #[test]
    fn record_puts_a_new_path_first_and_moves_an_old_one_to_the_front() {
        let mut s = with(&["/b", "/a"]);
        assert_eq!(list(&s), paths(&["/b", "/a"]));
        assert!(record(&mut s, Path::new("/c"), 5000));
        assert_eq!(list(&s), paths(&["/c", "/b", "/a"]));
        assert!(record(&mut s, Path::new("/a"), 6000));
        assert_eq!(list(&s), paths(&["/a", "/c", "/b"]));
        assert_eq!(s.history(KEY, NAME), ["/a", "/c", "/b"]);
    }

    #[test]
    fn record_keeps_at_most_twenty() {
        let mut s = Settings::default();
        for i in 0..=MAX {
            record(&mut s, Path::new(&format!("/r{i}")), i as i64);
        }
        let got = list(&s);
        assert_eq!(got.len(), MAX);
        assert_eq!(got[0], PathBuf::from(format!("/r{MAX}")));
        assert!(!got.contains(&PathBuf::from("/r0")));
    }

    #[test]
    fn record_of_the_first_path_changes_nothing() {
        let mut s = with(&["/a", "/b"]);
        let before = s.clone();
        assert!(!record(&mut s, Path::new("/a"), 1200 + REFRESH_SECS - 1));
        assert_eq!(
            s.keys().collect::<Vec<_>>(),
            before.keys().collect::<Vec<_>>()
        );
        assert_eq!(list(&s), list(&before));
    }

    #[cfg(unix)]
    #[test]
    fn record_skips_a_path_that_is_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let mut s = Settings::default();
        let bad = Path::new(std::ffi::OsStr::from_bytes(b"/caf\xe9"));
        assert!(!record(&mut s, bad, 1));
        assert!(list(&s).is_empty());
        assert_eq!(s.count_prefix(KEY), 0);
    }

    #[test]
    fn record_stores_windows_paths_without_the_verbatim_prefix() {
        let mut s = Settings::default();
        assert!(record(&mut s, Path::new(r"\\?\C:\src\r"), 1));
        assert!(record(&mut s, Path::new(r"\\?\UNC\server\share\r"), 2));
        assert_eq!(s.history(KEY, NAME), [r"\\server\share\r", r"C:\src\r"]);
        // The same folder recorded again is not a second entry.
        assert!(record(&mut s, Path::new(r"C:\src\r"), 3));
        assert_eq!(s.history(KEY, NAME), [r"C:\src\r", r"\\server\share\r"]);
    }

    #[test]
    fn list_skips_empty_values_and_repeated_paths() {
        let mut s = Settings::default();
        for (i, v) in ["/a", "", "/b", "/a", "/c"].iter().enumerate() {
            s.set(&format!(r"{KEY}\{NAME}{i}"), v);
        }
        assert_eq!(list(&s), paths(&["/a", "/b", "/c"]));
    }

    #[test]
    fn remove_takes_out_one_path_and_keeps_the_order() {
        let mut s = with(&["/a", "/b", "/c"]);
        assert!(remove(&mut s, Path::new("/b")));
        assert_eq!(list(&s), paths(&["/a", "/c"]));
        assert_eq!(s.history(KEY, NAME), ["/a", "/c"]);
        assert!(!remove(&mut s, Path::new("/nope")));
        assert_eq!(list(&s), paths(&["/a", "/c"]));
    }

    #[test]
    fn prune_drops_exactly_the_rejected_paths() {
        let mut s = with(&["/a", "/gone", "/b", "/also-gone"]);
        assert!(prune(&mut s, |p| !p.to_string_lossy().contains("gone")));
        assert_eq!(list(&s), paths(&["/a", "/b"]));
        assert!(!prune(&mut s, |_| true));
        assert_eq!(list(&s), paths(&["/a", "/b"]));
    }

    fn opened_values(s: &Settings) -> Vec<String> {
        s.history(KEY, OPENED)
    }

    #[test]
    fn record_stores_the_time_beside_the_path() {
        let mut s = Settings::default();
        assert!(record(&mut s, Path::new("/a"), 1_700_000_000));
        assert_eq!(
            s.get(r"History\RecentRepositories\opened0"),
            Some("1700000000 /a")
        );
        assert_eq!(
            entries(&s),
            [Entry {
                path: PathBuf::from("/a"),
                opened: Some(1_700_000_000)
            }]
        );
    }

    #[test]
    fn record_of_the_first_path_waits_for_the_refresh_window() {
        let mut s = Settings::default();
        assert!(record(&mut s, Path::new("/a"), 1000));
        assert!(!record(&mut s, Path::new("/a"), 1000 + REFRESH_SECS - 1));
        assert_eq!(opened_values(&s), ["1000 /a"]);
        assert!(record(&mut s, Path::new("/a"), 1000 + REFRESH_SECS));
        assert_eq!(opened_values(&s), ["1060 /a"]);
    }

    #[test]
    fn record_of_a_first_path_with_no_time_stores_one() {
        let mut s = Settings::default();
        s.set(r"History\RecentRepositories\path0", "/a");
        assert!(record(&mut s, Path::new("/a"), 1000));
        assert_eq!(opened_values(&s), ["1000 /a"]);
    }

    #[test]
    fn record_of_a_lower_path_moves_its_time_and_keeps_the_others() {
        let mut s = with(&["/a", "/b", "/c"]);
        assert_eq!(
            times(&s),
            [
                ("/a".into(), Some(1300)),
                ("/b".into(), Some(1200)),
                ("/c".into(), Some(1100))
            ]
        );
        assert!(record(&mut s, Path::new("/c"), 9000));
        assert_eq!(
            times(&s),
            [
                ("/c".into(), Some(9000)),
                ("/a".into(), Some(1300)),
                ("/b".into(), Some(1200))
            ]
        );
        assert_eq!(opened_values(&s), ["9000 /c", "1300 /a", "1200 /b"]);
    }

    #[test]
    fn entries_ignore_bad_opened_values() {
        let mut s = Settings::default();
        for (i, v) in ["/a", "/b", "/c", "/d"].iter().enumerate() {
            s.set(&format!(r"{KEY}\{NAME}{i}"), v);
        }
        for (i, v) in [
            "nospace",
            "abc /a",
            "500 /not-in-the-list",
            "700 /b",
            "800 /path with spaces",
        ]
        .iter()
        .enumerate()
        {
            s.set(&format!(r"{KEY}\{OPENED}{i}"), v);
        }
        assert_eq!(
            times(&s),
            [
                ("/a".into(), None),
                ("/b".into(), Some(700)),
                ("/c".into(), None),
                ("/d".into(), None)
            ]
        );
    }

    #[test]
    fn a_list_that_an_older_koopagit_reordered_keeps_each_time() {
        let mut s = with(&["/a", "/b", "/c"]);
        // The older version knows only `path<N>` and moves /c to the front.
        for (i, v) in ["/c", "/a", "/b"].iter().enumerate() {
            s.set(&format!(r"{KEY}\{NAME}{i}"), v);
        }
        assert_eq!(
            times(&s),
            [
                ("/c".into(), Some(1100)),
                ("/a".into(), Some(1300)),
                ("/b".into(), Some(1200))
            ]
        );
    }

    #[test]
    fn remove_and_prune_drop_the_time_and_leave_no_stale_key() {
        let mut s = with(&["/a", "/gone", "/b"]);
        assert!(remove(&mut s, Path::new("/a")));
        assert_eq!(opened_values(&s), ["1200 /gone", "1100 /b"]);
        assert_eq!(s.count_prefix(KEY), 4);
        assert!(prune(&mut s, |p| p != Path::new("/gone")));
        assert_eq!(opened_values(&s), ["1100 /b"]);
        assert_eq!(s.count_prefix(KEY), 2);
        assert!(s.get(&format!(r"{KEY}\{OPENED}1")).is_none());
    }

    #[test]
    fn an_extreme_stored_time_does_not_overflow() {
        let mut s = Settings::default();
        s.set(r"History\RecentRepositories\path0", "/a");
        s.set(
            r"History\RecentRepositories\opened0",
            "-9223372036854775808 /a",
        );
        assert!(record(&mut s, Path::new("/a"), 1000));
        assert_eq!(opened_values(&s), ["1000 /a"]);
    }
}
