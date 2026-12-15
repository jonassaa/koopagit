//! The recently opened repositories the landing page lists (`/command:welcome`).
//!
//! A history list in `settings.ini`, like TortoiseGit's `CHistoryCombo` lists:
//! `History\RecentRepositories\path0` is the most recent. Paths compare as
//! exact strings.

use std::path::{Path, PathBuf};

use crate::settings::Settings;

pub const KEY: &str = r"History\RecentRepositories";
pub const NAME: &str = "path";
/// How many repositories the list keeps.
pub const MAX: usize = 20;

/// Most recent first, without empty values or repeated paths.
pub fn list(settings: &Settings) -> Vec<PathBuf> {
    items(settings).into_iter().map(PathBuf::from).collect()
}

/// Puts `repo` first. False when nothing changed (already first, or not UTF-8).
pub fn record(settings: &mut Settings, repo: &Path) -> bool {
    let Some(repo) = repo.to_str().filter(|r| !r.is_empty()) else {
        return false;
    };
    let repo = without_verbatim(repo);
    let mut list = items(settings);
    if list.first() == Some(&repo) {
        return false;
    }
    list.retain(|i| *i != repo);
    list.insert(0, repo);
    list.truncate(MAX);
    settings.set_history(KEY, NAME, &list);
    true
}

/// Takes `repo` out of the list. False when it was not there.
pub fn remove(settings: &mut Settings, repo: &Path) -> bool {
    let Some(repo) = repo.to_str() else {
        return false;
    };
    let mut list = items(settings);
    let before = list.len();
    list.retain(|i| i != repo);
    if list.len() == before {
        return false;
    }
    settings.set_history(KEY, NAME, &list);
    true
}

/// Drops every entry for which `exists` is false. False when none was dropped.
pub fn prune(settings: &mut Settings, exists: impl Fn(&Path) -> bool) -> bool {
    let mut list = items(settings);
    let before = list.len();
    list.retain(|i| exists(Path::new(i)));
    if list.len() == before {
        return false;
    }
    settings.set_history(KEY, NAME, &list);
    true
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

    fn with(items: &[&str]) -> Settings {
        let mut s = Settings::default();
        for item in items.iter().rev() {
            assert!(record(&mut s, Path::new(item)));
        }
        s
    }

    #[test]
    fn record_puts_a_new_path_first_and_moves_an_old_one_to_the_front() {
        let mut s = with(&["/b", "/a"]);
        assert_eq!(list(&s), paths(&["/b", "/a"]));
        assert!(record(&mut s, Path::new("/c")));
        assert_eq!(list(&s), paths(&["/c", "/b", "/a"]));
        assert!(record(&mut s, Path::new("/a")));
        assert_eq!(list(&s), paths(&["/a", "/c", "/b"]));
        assert_eq!(s.history(KEY, NAME), ["/a", "/c", "/b"]);
    }

    #[test]
    fn record_keeps_at_most_twenty() {
        let mut s = Settings::default();
        for i in 0..=MAX {
            record(&mut s, Path::new(&format!("/r{i}")));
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
        assert!(!record(&mut s, Path::new("/a")));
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
        assert!(!record(&mut s, bad));
        assert!(list(&s).is_empty());
        assert_eq!(s.count_prefix(KEY), 0);
    }

    #[test]
    fn record_stores_windows_paths_without_the_verbatim_prefix() {
        let mut s = Settings::default();
        assert!(record(&mut s, Path::new(r"\\?\C:\src\r")));
        assert!(record(&mut s, Path::new(r"\\?\UNC\server\share\r")));
        assert_eq!(s.history(KEY, NAME), [r"\\server\share\r", r"C:\src\r"]);
        // The same folder recorded again is not a second entry.
        assert!(record(&mut s, Path::new(r"C:\src\r")));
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
}
