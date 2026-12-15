# Log window: tabs for multiple repositories — task plan

**Goal:** the Log window holds one repository per tab, with `×` and `+`, takes over second
launches through a local channel, and remembers its tabs between windows.

**Spec:** `docs/superpowers/specs/2026-12-15-log-window-tabs-for-multiple-repositorie-design.md`

## Drift

- `Settings` has no way to give back the file it was loaded from. A tab switch must read the
  settings file again (rule 14), so `koopagit_core::settings::Settings` gets a `path()` getter.
  The channel itself still uses `Settings::default_path()` (rule 24).
- `log.rs` is 5,100 lines, not 2,000; `build` alone is about 2,050. The split into creating the
  window and `bind` keeps the body of `build` as it is and changes only its weak window handles.
  Every `dlg.as_weak()` inside `bind` becomes a tab handle that gives no window once the tab is
  unbound. That is the live flag of Decision 10, checked at the one place every deferred callback
  already passes through. `LogActions` jobs reach the window only through `reload` and
  `show_text`, which use the same handle.
- The left tab's workers end because `bind` replaces every window callback and global callback
  the left tab set, which drops the closures that own its workers (the window already drops them
  the same way when it closes, `tests/log_release.rs`).
- The preview is the Light theme only. The tab row is built from `Theme` tokens as the spec's
  Design section says.

## Global constraints

- Tab row always shown in the tabbed Log, also with one tab; hidden in the commit picker
  (`/outfile:`) and in `open_for_test` windows (`tabs-visible: false` default).
- Tab width at most 220 px, at least 100 px; the row scrolls sideways beyond that; `+` stays
  visible at the right end.
- Labels: `<folder>`; `<folder>: <path in repo>`; `<folder>: <n> paths`; `…` when too long.
- Folder dialog title `Open Repository`, starting in the folder that holds the selected tab's
  repository. Error text `No valid git repository found.`
- Matching: same root, same canonical paths, same options without `/path`, `/pathfile`,
  `/bkpath`, `/wait`.
- Remembered list: `LogDialog\Tabs\Path<n>`, absolute roots, tab order, each once; writing it
  removes every old `Path<n>` key.
- Channel: Unix socket `log-window.sock` beside the settings file, mode `0600`; Windows pipe
  `\\.\pipe\koopagit-log-window-<first 16 hex of SHA-256 of the settings path>` with
  `FILE_FLAG_FIRST_PIPE_INSTANCE` and `PIPE_REJECT_REMOTE_CLIENTS`.
- Request: `koopagit-log 1\n`, then NUL-ended root and args (`to_args()`, absolute `/path:`, no
  `/wait`), at most 1 MiB. Answer: one byte, accepted or refused. Sender waits 5 seconds.
- No new keyboard shortcuts. No new crate.
- Title `<path> - Log Messages - KoopaGit`, `DialogTitles` 1 measured from the tab's root.

## File list

- `crates/koopagit-dialogs/src/logtabs.rs` (new): the tab model — `LogTab`, labels, matching,
  remembered list, restore filter, next selection after close.
- `crates/koopagit-dialogs/src/logchannel/mod.rs` (new): request encoding, `send`, `listen`.
- `crates/koopagit-dialogs/src/logchannel/unix.rs`, `windows.rs` (new): socket and pipe.
- `crates/koopagit-dialogs/src/log.rs`: window creation, `bind`/`Binding`, tab handle, tabbed
  `run`, `open_tabs_for_test`.
- `crates/koopagit-dialogs/src/lib.rs`: `window_title_in`, the new modules.
- `crates/koopagit-ui/ui/log.slint`: `LogTabView`, tab properties and callbacks, the tab row.
- `crates/koopagit-core/src/settings.rs`: `Settings::path()`.
- `crates/koopagit-dialogs/Cargo.toml`: the `windows-sys` features for the pipe.
- `crates/koopagit-dialogs/tests/log_tabs_live.rs` (new): live tests of the tabbed window.
- `docs/divergences.md`: the Log tabs row.

## Tasks

### Task 1: the tab model

Deliverable: `logtabs.rs` with every rule of the tab model, tested without a window or a
repository. Spec: rules 3, 10, 18, 21 to 23; Design "Code layout" first bullet; Testing
"logtabs unit tests".

Produces: `LogTab { root: PathBuf, paths: Vec<PathBuf>, invocation: Invocation, filter: String,
commit: Option<String> }` with `LogTab::whole(root)` and `LogTab::launched(root, paths,
invocation)`; `LogTab::label(&self) -> String`; `LogTab::matches(&self, other) -> bool`;
`find(tabs, tab) -> Option<usize>`; `read_remembered(&Settings) -> Vec<PathBuf>`;
`write_remembered(&mut Settings, &[LogTab])`; `restore(roots, discover: impl Fn(&Path) ->
Option<PathBuf>) -> Vec<LogTab>`; `after_close(len, closed, selected) -> Option<usize>`.

### Task 2: the tabbed Log window

Deliverable: the Log window shows the tab row, switches repositories in one window, opens a tab
with `+`, closes tabs with `×`, remembers and restores the tabs, and the commit picker stays as
it is. Spec: rules 1 to 7, 9 to 23; Design `log.rs`, `log.slint`, `lib.rs`; Docs; Testing "Live
tests".

Files: `log.rs`, `log.slint`, `lib.rs`, `settings.rs`, `divergences.md`, `log_tabs_live.rs`.

Produces: `bind(&LogDialog, &mut Context, &TabView) -> DialogResult<Binding>`;
`Binding::unbind(self, &LogDialog)` (clears the live flag, runs `Finish`); `Binding::view(&self,
&LogDialog) -> (String, Option<String>)` (kept filter and commit); `window_title_in(root, path,
dialog)`; `Tabs` controller in `log.rs` with `open(tab) -> usize` (add or select, rule 10) used
by `+` and, in task 3, by the channel; `open_tabs_for_test(roots, settings)`.

### Task 3: the channel between launches

Deliverable: a second `koopagit log` hands its repository to the open Log window, which adds or
selects the tab and comes forward; the launch ends at once. Spec: rules 8, 24 to 30; Design
`logchannel/`, `Cargo.toml`; Testing "logchannel tests".

Files: `logchannel/mod.rs`, `logchannel/unix.rs`, `logchannel/windows.rs`, `Cargo.toml`,
`log.rs`, `lib.rs`.

Produces: `Request { root: PathBuf, args: Vec<OsString> }` with `encode`/`decode`;
`send(&Request) -> Sent` (`Accepted`, `Refused`, `NoWindow`); `listen(on_request) ->
Option<Listener>`, where the callback runs on the UI thread and returns accepted or refused, and
dropping `Listener` stops it and removes the socket file.

## Spec coverage

- Rules 1 to 6 (tab row): task 2. Rule 7 (`+`): task 2. Rule 8 (second launch): task 3.
- Rules 9 to 10: task 1 (matching), task 2 (picker). Rules 11 to 17 (switching): task 2.
- Rules 18 to 20 (closing): task 1 (next tab), task 2. Rules 21 to 23 (remembering): task 1, 2.
- Rules 24 to 30 (channel): task 3. Docs: task 2. To-dos: none.
