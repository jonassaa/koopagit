//! The Settings dialog's search (#204): an index of everything a person can
//! look for, built once from the sections, and word matching over it.

use std::ops::Range;

use koopagit_shell::menu::settings_entries;

use super::pages::{self, ADVANCED, Kind, Page, REMOVED_PAGES, Special, Store};

/// What choosing a result opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// The top of a section (index into the pages).
    Section(usize),
    /// An option: section, and option index in that section.
    Option(usize, usize),
    /// A row of the context menu table.
    MenuEntry(usize),
    /// The "Restore Default" button under the context menu table.
    MenuRestore,
    /// A shown Advanced value: its index among the shown ones.
    Advanced(usize),
    /// Nothing: a hidden option, a hidden Advanced value or a removed page.
    None,
}

/// One searchable thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub label: String,
    pub help: String,
    /// "Category › Section", or "Category" for a removed page.
    pub location: String,
    /// The settings key, or empty.
    pub key: String,
    pub target: Target,
    /// False for what KoopaGit does not have; such a result cannot be chosen.
    pub available: bool,
    /// Everything a word may match, lowercased.
    text: String,
}

/// A matching entry, and the byte ranges of the matched words in its label
/// and help.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub entry: usize,
    pub label: Vec<Range<usize>>,
    pub help: Vec<Range<usize>>,
}

fn entry(
    label: &str,
    help: &str,
    category: &str,
    section: &str,
    key: &str,
    target: Target,
    available: bool,
) -> Entry {
    let location = if section.is_empty() {
        category.to_owned()
    } else {
        format!("{category} › {section}")
    };
    let label = label.replace('\n', " ");
    let text = [label.as_str(), help, category, section, key]
        .join("\n")
        .to_lowercase();
    Entry {
        label,
        help: help.to_owned(),
        location,
        key: key.to_owned(),
        target,
        available,
        text,
    }
}

/// The settings key an option stores to, or empty.
fn key_of(store: &Store) -> &'static str {
    match store {
        Store::Reg(k, _) | Store::Git(k) | Store::ProgMode(k) | Store::ProgPath(k) => k,
        Store::BlockTrust(_) => "MergeBlockTrustBehavior",
        _ => "",
    }
}

/// Builds the index in dialog order: category by category, each section
/// with its options, and a category's removed pages after its sections.
pub fn index(pages: &[Page]) -> Vec<Entry> {
    let categories = pages::categories();
    let mut out = Vec::new();
    for (c, cat) in categories.iter().enumerate() {
        for (p, page) in pages.iter().enumerate().filter(|(_, p)| p.category == c) {
            let at = |label: &str, help: &str, key: &str, target, available| {
                entry(label, help, cat.label, page.label, key, target, available)
            };
            out.push(at(
                page.label,
                page.description,
                "",
                Target::Section(p),
                true,
            ));
            if page.special == Special::ContextMenu {
                for (i, (_, label, help)) in settings_entries().into_iter().enumerate() {
                    out.push(at(&label, help, "", Target::MenuEntry(i), true));
                }
                out.push(at(
                    "Restore Default",
                    "Sets both columns of the table back to the entries TortoiseGit shows by default.",
                    "",
                    Target::MenuRestore,
                    true,
                ));
            }
            if page.special == Special::Advanced {
                let mut shown = 0;
                for e in ADVANCED {
                    let target = if e.read {
                        shown += 1;
                        Target::Advanced(shown - 1)
                    } else {
                        Target::None
                    };
                    out.push(at(e.name, e.help, e.name, target, e.read));
                }
            }
            for (o, opt) in page.options.iter().enumerate() {
                let label = opt.label.trim();
                let skip = label.is_empty()
                    || matches!(opt.kind, Kind::Note)
                    || matches!(opt.kind, Kind::Button(_)) && matches!(label, "Browse..." | "...");
                if skip {
                    continue;
                }
                let (target, available) = if opt.unavailable {
                    (Target::None, false)
                } else {
                    (Target::Option(p, o), true)
                };
                out.push(at(label, opt.help, key_of(&opt.store), target, available));
            }
        }
        for r in REMOVED_PAGES.iter().filter(|r| r.category == c) {
            out.push(entry(
                r.label,
                r.help,
                cat.label,
                r.section,
                "",
                Target::None,
                false,
            ));
        }
    }
    out
}

/// The byte ranges of `words` in `text`, merged; none when lowercasing
/// changes the byte length (the ranges would not fit the original).
fn ranges(text: &str, words: &[String]) -> Vec<Range<usize>> {
    let lower = text.to_lowercase();
    if lower.len() != text.len() {
        return Vec::new();
    }
    let mut found: Vec<Range<usize>> = Vec::new();
    for w in words {
        let mut from = 0;
        while let Some(i) = lower[from..].find(w.as_str()) {
            let start = from + i;
            found.push(start..start + w.len());
            from = start + w.len();
        }
    }
    found.sort_by_key(|r| (r.start, r.end));
    let mut merged: Vec<Range<usize>> = Vec::new();
    for r in found {
        match merged.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => merged.push(r),
        }
    }
    merged
}

/// The entries that hold every word of `text`, in any order and case: first
/// those whose label holds every word, then the others, each in dialog order.
/// An empty or blank text gives none.
pub fn search(index: &[Entry], text: &str) -> Vec<Hit> {
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let (mut by_label, mut others) = (Vec::new(), Vec::new());
    for (i, e) in index.iter().enumerate() {
        if !words.iter().all(|w| e.text.contains(w.as_str())) {
            continue;
        }
        let hit = Hit {
            entry: i,
            label: ranges(&e.label, &words),
            help: ranges(&e.help, &words),
        };
        let label = e.label.to_lowercase();
        if words.iter().all(|w| label.contains(w.as_str())) {
            by_label.push(hit);
        } else {
            others.push(hit);
        }
    }
    by_label.extend(others);
    by_label
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::pages::{Env, pages};

    fn env(in_repo: bool, is_windows: bool) -> Env {
        Env {
            in_repo,
            is_windows,
            git_version: "2.45.0".into(),
            ..Env::default()
        }
    }

    fn found<'a>(idx: &'a [Entry], text: &str) -> Vec<&'a Entry> {
        search(idx, text).iter().map(|h| &idx[h.entry]).collect()
    }

    #[test]
    fn words_match_in_any_order_and_case() {
        let idx = index(&pages(&env(true, false)));
        let a = found(&idx, "GRAVATAR enable");
        let b = found(&idx, "enable gravatar");
        assert_eq!(a, b);
        assert_eq!(a[0].label, "Enable Gravatar");
        assert!(found(&idx, "gravatar zzzqqq").is_empty());
        assert!(search(&idx, "").is_empty());
        assert!(search(&idx, "   ").is_empty());
    }

    #[test]
    fn key_and_section_title_find_the_option() {
        let idx = index(&pages(&env(true, false)));
        let by_key = found(&idx, "EnableGravatar");
        assert!(by_key.iter().any(|e| e.label == "Enable Gravatar"));
        let gravatar = by_key
            .iter()
            .find(|e| e.label == "Enable Gravatar")
            .unwrap();
        assert_eq!(gravatar.location, "Log › Avatars");
        assert_eq!(gravatar.key, "EnableGravatar");
        assert!(matches!(gravatar.target, Target::Option(_, _)));
        let by_section = found(&idx, "avatars");
        assert!(by_section.iter().any(|e| e.label == "Enable Gravatar"));
        // The section itself comes first: its label matches.
        assert_eq!(by_section[0].label, "Avatars");
        assert!(matches!(by_section[0].target, Target::Section(_)));
    }

    #[test]
    fn the_collapse_option_is_found_by_its_help_and_its_key() {
        let idx = index(&pages(&env(true, false)));
        for text in ["whole file", "Collapsed"] {
            let hits = found(&idx, text);
            let e = hits
                .iter()
                .find(|e| e.label == "Collapse unchanged lines")
                .unwrap_or_else(|| panic!("{text:?} does not find the option"));
            assert!(e.location.ends_with("Diff viewer"), "{}", e.location);
        }
    }

    #[test]
    fn label_matches_come_first_then_dialog_order() {
        let idx = index(&pages(&env(true, false)));
        let hits = search(&idx, "colour");
        let label_match = |h: &Hit| idx[h.entry].label.to_lowercase().contains("colour");
        let first_other = hits.iter().position(|h| !label_match(h)).unwrap();
        assert!(hits[first_other..].iter().all(|h| !label_match(h)));
        assert!(
            hits[..first_other]
                .windows(2)
                .all(|w| w[0].entry < w[1].entry)
        );
        assert!(
            hits[first_other..]
                .windows(2)
                .all(|w| w[0].entry < w[1].entry)
        );
    }

    #[test]
    fn matched_words_are_marked() {
        let idx = index(&pages(&env(true, false)));
        let hits = search(&idx, "gravatar enable");
        let h = hits
            .iter()
            .find(|h| idx[h.entry].label == "Enable Gravatar")
            .unwrap();
        assert_eq!(h.label, vec![0..6, 7..15]);
    }

    #[test]
    fn hidden_options_and_removed_pages_are_not_available() {
        let idx = index(&pages(&env(true, false)));
        let auto = found(&idx, "auto-completion of file paths");
        let auto = auto
            .iter()
            .find(|e| e.label == "Use auto-completion of file paths and keywords")
            .unwrap();
        assert!(!auto.available);
        assert_eq!(auto.target, Target::None);
        assert_eq!(auto.location, "Commit › Commit dialog");
        assert!(!auto.help.is_empty());
        let cred = found(&idx, "credential");
        let cred = cred.iter().find(|e| e.label == "Credential").unwrap();
        assert!(!cred.available);
        assert_eq!(cred.location, "Git");
        // A hidden Advanced value, and a shown one.
        let cache = found(&idx, "CacheTrayIcon");
        assert!(!cache[0].available);
        let fetch = found(&idx, "FetchVerbose");
        assert_eq!(fetch[0].target, Target::Advanced(0));
    }

    #[test]
    fn context_menu_entries_are_found_by_their_help() {
        let idx = index(&pages(&env(true, false)));
        let hits = found(&idx, "stash");
        assert!(hits.iter().any(|e| matches!(e.target, Target::MenuEntry(_))
            && e.location == "File manager › Context menu"));
        // By help text alone: "Stash Apply" help mentions applying a stash.
        let help_only = idx
            .iter()
            .find(|e| matches!(e.target, Target::MenuEntry(_)) && e.label == "Stash Apply")
            .unwrap();
        assert!(help_only.help.to_lowercase().contains("stash"));
        assert!(idx.iter().all(|e| !e.label.contains('&')));
    }

    #[test]
    fn the_context_menu_restore_default_button_is_found() {
        let idx = index(&pages(&env(true, false)));
        let hits = found(&idx, "restore default");
        let restore = hits
            .iter()
            .find(|e| e.location == "File manager › Context menu")
            .expect("the table's Restore Default button");
        assert_eq!(restore.label, "Restore Default");
        assert_eq!(restore.target, Target::MenuRestore);
        assert!(restore.available);
        assert!(!restore.help.is_empty() && restore.help.chars().count() <= 200);
    }

    #[test]
    fn what_is_not_built_here_is_not_indexed() {
        let outside = index(&pages(&env(false, false)));
        assert!(outside.iter().all(|e| !e.location.ends_with("Remotes")));
        assert!(
            outside
                .iter()
                .all(|e| !e.location.ends_with("Issue tracker"))
        );
        let inside = index(&pages(&env(true, false)));
        assert!(inside.iter().any(|e| e.location == "Git › Remotes"));
        // Windows-only options are built only on Windows.
        let win = index(&pages(&env(true, true)));
        let only_windows: Vec<&Entry> = win
            .iter()
            .filter(|w| {
                !inside
                    .iter()
                    .any(|e| e.label == w.label && e.location == w.location)
            })
            .collect();
        assert!(!only_windows.is_empty());
        assert!(
            found(&outside, "Browse...")
                .iter()
                .all(|e| e.label != "Browse...")
        );
    }
}
