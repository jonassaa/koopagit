//! The Log window's tabs (#177): one window switches between repositories
//! (one test per binary: the testing backend's event loop can be set up
//! once per process).

mod common;

use std::path::{Path, PathBuf};

use common::*;
use koopagit_core::git_cli::Git;
use koopagit_core::launcher::Invocation;
use koopagit_core::settings::Settings;
use koopagit_dialogs::{LogDialog, log, worker};
use slint::{ComponentHandle, Model};

/// A repository `name` in `dir` with one commit per message.
fn repo(dir: &Path, name: &str, messages: &[&str]) -> PathBuf {
    let root = dir.join(name);
    std::fs::create_dir(&root).unwrap();
    let git = Git::new(&root);
    git.run(["init", "-q", "-b", "main"]).unwrap();
    git.run(["config", "user.name", "T"]).unwrap();
    git.run(["config", "user.email", "t@example.com"]).unwrap();
    for (i, m) in messages.iter().enumerate() {
        std::fs::write(root.join("f.txt"), format!("{i}\n")).unwrap();
        git.run(["add", "-A"]).unwrap();
        git.run(["commit", "-q", "-m", m]).unwrap();
    }
    root.canonicalize().unwrap()
}

fn labels(d: &LogDialog) -> Vec<String> {
    let tabs = d.get_tabs();
    (0..tabs.row_count())
        .map(|i| tabs.row_data(i).unwrap().label.to_string())
        .collect()
}

/// The commits listed, without the working-tree row.
fn messages(d: &LogDialog) -> Vec<String> {
    let rows = d.get_rows();
    (0..rows.row_count())
        .map(|i| rows.row_data(i).unwrap())
        .filter(|r| !r.wc)
        .map(|r| r.message.to_string())
        .collect()
}

/// The current row's message.
fn current(d: &LogDialog) -> Option<String> {
    let row = usize::try_from(d.get_current_row()).ok()?;
    d.get_rows().row_data(row).map(|r| r.message.to_string())
}

/// Waits until the list shows exactly `want`.
fn wait_rows(d: &LogDialog, want: &[&str]) -> bool {
    let weak = d.as_weak();
    let want: Vec<String> = want.iter().map(|s| s.to_string()).collect();
    spin_until(move || {
        weak.upgrade()
            .is_some_and(|d| !d.get_loading() && messages(&d) == want)
    })
}

#[test]
fn tabs_switch_repositories_in_one_window() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().unwrap();
    let alpha = repo(dir.path(), "alpha", &["alpha 0", "alpha 1", "alpha 2"]);
    let beta = repo(dir.path(), "beta", &["beta 0", "beta 1"]);
    let settings_path = dir.path().join("settings.ini");
    std::fs::write(&settings_path, "").unwrap();

    // The commit picker has no tab row.
    let picker = log::open_for_test_with(
        alpha.clone(),
        Vec::new(),
        Invocation::new("log").with("outfile", dir.path().join("out.txt")),
        Settings::default(),
    )
    .unwrap();
    assert!(!picker.get_tabs_visible(), "the commit picker has no tabs");
    drop(picker);

    // What a Log opened on beta alone shows.
    let alone = log::open_for_test(beta.clone()).unwrap();
    alone.show().unwrap();
    let ok = wait_rows(&alone, &["beta 1", "beta 0"]);
    assert!(ok, "{:?} loading={}", messages(&alone), alone.get_loading());
    let (alone_label, alone_title) = (alone.get_ref_label(), alone.get_dialog_title());
    drop(alone);
    assert!(spin_until(|| true));
    let before = worker::live_sinks();

    // A remembered alpha, a folder that is no longer a repository, and a
    // launch in beta.
    let gone = dir.path().join("gone");
    let (dlg, close) = log::open_tabs_for_test(
        vec![alpha.clone(), gone, beta.clone()],
        Settings::load(&settings_path).unwrap(),
    )
    .unwrap();
    dlg.show().unwrap();
    assert!(dlg.get_tabs_visible());
    assert_eq!(
        labels(&dlg),
        ["alpha", "beta"],
        "the missing folder is skipped"
    );
    assert_eq!(dlg.get_current_tab(), 1, "the launched tab is selected");
    assert!(wait_rows(&dlg, &["beta 1", "beta 0"]));
    let one_tab = worker::live_sinks();
    assert!(one_tab > before, "the tab's workers are live");

    // A switch while beta's history may still load ends with alpha's rows
    // only, and the window looks as a Log opened on alpha.
    dlg.invoke_refresh();
    dlg.invoke_tab_selected(0);
    assert_eq!(dlg.get_current_tab(), 0);
    assert!(wait_rows(&dlg, &["alpha 2", "alpha 1", "alpha 0"]));
    assert!(dlg.get_dialog_title().contains("alpha"));
    assert_eq!(
        worker::live_sinks(),
        one_tab,
        "only the selected tab's workers are live"
    );

    // Alpha keeps its filter and current commit; beta matches a Log
    // opened on it alone.
    dlg.set_filter_text("alpha 1".into());
    dlg.invoke_filter_changed();
    assert!(wait_rows(&dlg, &["alpha 1"]));
    let row = (0..dlg.get_rows().row_count())
        .find(|&i| !dlg.get_rows().row_data(i).unwrap().wc)
        .unwrap();
    dlg.invoke_row_pressed(row as i32, false, false);
    assert_eq!(current(&dlg).as_deref(), Some("alpha 1"));
    dlg.invoke_tab_selected(1);
    assert!(wait_rows(&dlg, &["beta 1", "beta 0"]));
    assert_eq!(dlg.get_filter_text(), "", "beta has no filter");
    assert_eq!(dlg.get_ref_label(), alone_label);
    assert_eq!(dlg.get_dialog_title(), alone_title);
    dlg.invoke_tab_selected(0);
    assert_eq!(dlg.get_filter_text(), "alpha 1", "alpha's filter is kept");
    assert!(wait_rows(&dlg, &["alpha 1"]));
    assert_eq!(
        current(&dlg).as_deref(),
        Some("alpha 1"),
        "alpha's commit is current again"
    );

    // Closing the selected first tab selects its right neighbour; the
    // open tabs are remembered when the window closes.
    dlg.invoke_tab_closed(0);
    assert_eq!(labels(&dlg), ["beta"]);
    assert_eq!(dlg.get_current_tab(), 0);
    assert!(wait_rows(&dlg, &["beta 1", "beta 0"]));
    dlg.hide().unwrap();
    close();
    let stored = Settings::load(&settings_path).unwrap();
    assert_eq!(
        stored.get(r"LogDialog\Tabs\Path0"),
        Some(beta.to_str().unwrap())
    );
    assert_eq!(stored.get(r"LogDialog\Tabs\Path1"), None);
    drop(dlg);

    // Closing the last tab closes the window and forgets the tabs.
    let (dlg, close) =
        log::open_tabs_for_test(vec![alpha.clone()], Settings::load(&settings_path).unwrap())
            .unwrap();
    dlg.show().unwrap();
    assert_eq!(
        labels(&dlg),
        ["beta", "alpha"],
        "the remembered beta opens too"
    );
    dlg.invoke_tab_closed(1);
    assert_eq!(labels(&dlg), ["beta"]);
    assert_eq!(dlg.get_current_tab(), 0, "the tab to the left");
    dlg.invoke_tab_closed(0);
    assert!(!dlg.window().is_visible(), "the last tab closes the window");
    close();
    let stored = Settings::load(&settings_path).unwrap();
    assert_eq!(stored.count_prefix(r"LogDialog\Tabs"), 0);
}
