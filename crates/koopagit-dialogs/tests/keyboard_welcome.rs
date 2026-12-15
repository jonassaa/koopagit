//! Keyboard behaviour of the landing page: the list has the focus when the
//! page opens, and arrows, Home, End, Enter, Delete, Alt+O, Alt+S and Escape work.

mod common;

use std::cell::Cell;
use std::rc::Rc;

use common::*;
use koopagit_dialogs::*;
use slint::{ComponentHandle, ModelRc, VecModel};

fn rows(n: usize) -> ModelRc<RecentRow> {
    ModelRc::new(VecModel::from(
        (0..n)
            .map(|i| RecentRow {
                name: format!("repo{i}").into(),
                path: format!("/src/repo{i}").into(),
                branch: "main".into(),
                detached: false,
                opened: "Yesterday".into(),
            })
            .collect::<Vec<_>>(),
    ))
}

/// The last row a callback got (-1 for none yet).
fn last_row() -> (Rc<Cell<i32>>, impl Fn(i32) + 'static) {
    let v = Rc::new(Cell::new(-1));
    let c = v.clone();
    (v, move |i| c.set(i))
}

fn page(n: usize) -> WelcomeDialog {
    init();
    let dlg = WelcomeDialog::new().unwrap();
    enable_access_keys!(dlg);
    dlg.set_rows(rows(n));
    dlg.set_selected(if n == 0 { -1 } else { 0 });
    dlg.show().unwrap();
    dlg
}

#[test]
fn arrows_home_and_end_move_the_selection_and_stop_at_the_ends() {
    let dlg = page(4);
    let win = dlg.window();
    press(win, K::UpArrow);
    assert_eq!(dlg.get_selected(), 0);
    press(win, K::DownArrow);
    press(win, K::DownArrow);
    assert_eq!(dlg.get_selected(), 2);
    press(win, K::End);
    assert_eq!(dlg.get_selected(), 3);
    press(win, K::DownArrow);
    assert_eq!(dlg.get_selected(), 3);
    press(win, K::Home);
    assert_eq!(dlg.get_selected(), 0);
}

#[test]
fn enter_opens_and_delete_removes_the_selected_entry() {
    let dlg = page(3);
    let win = dlg.window();
    let (opened, on_open) = last_row();
    let (removed, on_remove) = last_row();
    dlg.on_open(on_open);
    dlg.on_remove(on_remove);
    press(win, K::Return);
    assert_eq!(opened.get(), 0);
    press(win, K::DownArrow);
    press(win, K::Return);
    assert_eq!(opened.get(), 1);
    press(win, K::Delete);
    assert_eq!(removed.get(), 1);
}

#[test]
fn alt_o_alt_s_and_escape() {
    let dlg = page(2);
    let win = dlg.window();
    let (open_repo, on_open_repo) = counter();
    let (settings, on_settings) = counter();
    let (close, on_close) = counter();
    dlg.on_open_repository(on_open_repo);
    dlg.on_settings(on_settings);
    dlg.on_close_window(on_close);
    alt(win, "o");
    assert_eq!(open_repo.get(), 1);
    alt(win, "s");
    assert_eq!(settings.get(), 1);
    press(win, K::Escape);
    assert_eq!(close.get(), 1);
}

#[test]
fn an_empty_list_ignores_enter_delete_and_the_arrows() {
    let dlg = page(0);
    let win = dlg.window();
    let (opened, on_open) = last_row();
    let (removed, on_remove) = last_row();
    dlg.on_open(on_open);
    dlg.on_remove(on_remove);
    for key in [K::Return, K::Delete, K::DownArrow, K::UpArrow, K::End] {
        press(win, key);
    }
    assert_eq!(
        (opened.get(), removed.get(), dlg.get_selected()),
        (-1, -1, -1)
    );
    // Escape still closes the page.
    let (close, on_close) = counter();
    dlg.on_close_window(on_close);
    press(win, K::Escape);
    assert_eq!(close.get(), 1);
}
