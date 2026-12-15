//! The Log's Pull... button is disabled in a bare repository and enabled in a
//! normal one (one test per binary: the testing backend's event loop can be
//! set up once per process).

use koopagit_core::git_cli::Git;
use koopagit_dialogs::log;

#[test]
fn pull_button_follows_the_repository() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    let normal = tempfile::tempdir().unwrap();
    let git = Git::new(normal.path());
    git.run(["init", "-q", "-b", "main"]).unwrap();
    let dlg = log::open_for_test(normal.path().to_owned()).unwrap();
    assert!(dlg.get_pull_enabled(), "a normal repository can pull");

    let bare = tempfile::tempdir().unwrap();
    Git::new(bare.path())
        .run(["init", "-q", "--bare", "-b", "main"])
        .unwrap();
    let dlg = log::open_for_test(bare.path().to_owned()).unwrap();
    assert!(!dlg.get_pull_enabled(), "a bare repository cannot pull");
}
