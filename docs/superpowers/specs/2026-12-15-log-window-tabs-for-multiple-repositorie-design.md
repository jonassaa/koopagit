# Log window: tabs for multiple repositories

Issue: #177
Preview: 2026-12-15-log-window-tabs-for-multiple-repositorie-design.preview.html

## Goal

The Log window (`/command:log`) holds several repositories at once, one per tab. A row of tabs
sits at the top of the window. Each tab has an `×` that closes it, and a `+` at the end of the row
opens another repository. A second `koopagit log` (or Show Log from a file manager) adds a tab to
the Log window that is already open, instead of opening a second window. When the window closes,
its tabs are remembered, and the next Log window opens them again.

TortoiseGit's Log has no tabs. This is an addition the user asked for, and it is recorded in
`docs/divergences.md`.

## What is there today

- **One process per Log.** Each `koopagit log` runs in its own launcher process. Without `/wait`
  the launcher starts a copy of itself with `/wait` (`crates/koopagit-proc/src/detach.rs`). The
  copy runs the git checks, finds the repository (`Repo::discover_including_bare`,
  `Needs::WorkingTreeOrBare`), sets its current folder to the repository root, and calls
  `koopagit_dialogs::log::run(ctx)` (`crates/koopagit-proc/src/main.rs`, `dispatch`). Nothing in
  the tree lets one KoopaGit process talk to another.
- **One window, one repository.** `crates/koopagit-dialogs/src/log.rs`, `build(ctx)`, creates
  the `LogDialog` window and ties it to one repository: about 2,000 lines that set properties
  from the settings and the command line, start the workers (`LatestWorker` in `worker.rs`,
  `background` jobs, timers), and bind every callback. It returns the window and `Finish`, the
  closure that saves the Log's settings when the window closes. `run` remembers the window's size
  and divider positions (`window::run_with`), runs it, then calls `Finish`.
- **Workers.** A `LatestWorker` drops every result that arrives after it is dropped (its result
  sink is removed). A `background` job's `done` and a `spawn_launcher_then` callback always run,
  and they reach the window through a weak handle.
- **Commit picker.** `/command:log /outfile:<file>` is the commit picker that other dialogs start
  as a separate process (`docs/divergences.md`, "Ref and commit pickers"). OK writes the chosen
  commit to the file.
- **Window titles.** `window_title` (`crates/koopagit-dialogs/src/lib.rs`) shortens a path by the
  `DialogTitles` setting, measured from one repository root that the launcher sets once per
  process (`set_title_mode`).
- **Settings.** `koopagit_core::settings::Settings` is a text file (`settings.ini`, beside it the
  action log). `Settings::default_path()` honours `KOOPAGIT_SETTINGS`. Per-repository Log
  settings use `workdir_key` in their key (`LogDialog\AllBranch\<key>` and others), and `Finish`
  saves them.
- **Folder picker.** `crate::pick::folder(title, start)` shows the system's folder dialog.
- **Layout.** `crates/koopagit-ui/ui/log.slint`: the top row is the ref label, From/To dates and
  the filter box. Below it is the Jump row, which ends with `Fetch...`, `Pull...` and `Push...`
  (#175). The window's `min-width` is 680 px.

## Behaviour

### The tab row

1. **Where.** A row of tabs is the first row of the Log window, above the ref label row, across
   the whole width. It is always shown, also with one tab.
2. **A tab.** Each tab shows a label and an `×` at its right end. The selected tab is drawn
   raised and joined to the window below it. The other tabs are flat. A tab under the mouse gets
   the hover colour.
3. **The label.**
   - A tab on a whole repository shows the repository folder's name (`koopagit`, or `site.git`
     for a bare repository).
   - A tab opened on one file or folder shows `<folder name>: <path in the repository>`, for
     example `koopagit: crates/koopagit-core`.
   - A tab opened on several paths shows `<folder name>: <n> paths`.
   - A label longer than the tab's width ends in `…`.
4. **The `+`.** A `+` button follows the last tab. It opens a folder dialog titled
   `Open Repository`, which starts in the folder that holds the selected tab's repository.
5. **Many tabs.** Tabs share the row's width. Each tab is at most 220 px wide and shrinks down to
   100 px. When the tabs do not fit at 100 px each, the row scrolls sideways. The mouse wheel
   scrolls it, and selecting a tab scrolls that tab into view. The `+` always stays visible at
   the right end.
6. **Keyboard.** No new shortcuts. Ctrl+Tab and Ctrl+Shift+Tab already move focus into the diff
   pane, and they keep doing that.

### Opening a repository in a tab

7. **With `+`.** After a folder is picked, the Log finds its repository the way `koopagit log`
   does (`Repo::discover_including_bare`). Without a repository, a message box says
   `No valid git repository found.` and no tab opens. With one, a tab for the whole repository
   is added at the end of the row and selected. When a tab already shows exactly that (see
   rule 10), that tab is selected and no tab is added.
8. **With a second launch.** When a Log window is already open for the same user and the same
   settings file, `koopagit log ...` (any form: `/command:log`, the subcommand, no arguments, the
   file managers' Show Log, and the Log entries of other dialogs) does not open a second window.
   The launch passes its repository, paths and options to the open window and ends at once. The
   window adds a tab for it at the end of the row (or selects the tab that matches, rule 10),
   selects it, comes out of the minimized state and asks the system to bring it to the front.
   - The launch ends after the window accepted the tab. With `/wait` it also ends then, not when
     the window closes.
   - When no Log window is open, or the open one does not answer within 5 seconds, or it is
     closing, the launch opens its own Log window as it does today.
9. **Not tabbed.** The commit picker (`/outfile:`) works as today. It opens its own window, never
   passes itself to an open Log window, shows no tab row, and neither reads nor writes the
   remembered tabs. It also does not answer other launches.
10. **Same tab.** A launch or a `+` matches an open tab when both have the same repository root,
    the same paths inside it (none means the whole repository) and the same other command-line
    options. Paths are compared after `canonicalize`. Options are compared without `/path`,
    `/pathfile`, `/bkpath` and `/wait`. A tab restored from the remembered list, or opened with
    `+`, is a whole repository with no options. So `koopagit log` in a repository whose tab is
    already open selects that tab. `Show log` with `/range:old..HEAD` after a pull opens a new
    tab.

### Switching tabs

11. **One window.** Clicking another tab keeps the same window, at the same place and size. The
    Log is set up again for that tab's repository, as when it opens, and loads its history as
    Refresh does. While it loads, the Log shows its usual loading state.
12. **What a tab keeps.** When a person leaves a tab, the tab keeps its filter text and the id
    of its current commit (or the working-tree row). When the person comes back:
    - the filter box shows the kept text, and the list is filtered by it, as `/findstring` does
      at launch;
    - when the history has loaded and the kept commit is in the list, that row is selected and
      scrolled into view. Otherwise the Log selects the way it does when it opens.
    The scroll position, the file list's selection and the diff are not kept.
13. **What the window keeps.** The window's size, place, divider positions and Diff column
    visibility belong to the window, not to a tab, and stay as they are when the tab changes.
14. **Per-repository settings.** Before the switch, the Log saves the left tab's settings, as it
    does today when the window closes (`Finish`: Show Whole Project, All Branches, the label
    choices, gravatar, columns, and the rest). The new tab reads the settings file again, so it
    sees what the left tab just saved.
15. **Nothing from the left tab reaches the window.** After a switch, no result of the left
    tab's workers, background jobs, timers or launched dialogs changes the window. The left tab's
    worker threads end. A `Fetch...`, `Pull...` or `Push...` dialog started from the left tab
    does not refresh the Log when it closes, because the left tab reloads when it is selected
    again.
16. **Title and current folder.** The window title follows the selected tab, as
    `<path> - Log Messages - KoopaGit`. With `DialogTitles` set to 1, the path is shortened from
    the selected tab's repository root. The process's current folder becomes the selected tab's
    repository root, as the launcher sets it today for the one repository.
17. **A repository that is gone.** When a selected tab's repository can no longer be opened, a
    message box says `No valid git repository found.` and the tab closes (rule 18).

### Closing tabs and the window

18. **`×` on a tab.** The tab closes. When it was the selected tab, the tab to its right is
    selected, or the tab to its left when it was the last in the row. Closing a tab that is not
    selected does not reload the selected one. The closed tab's settings are saved first when it
    was the selected tab.
19. **The last tab.** Closing the last tab closes the window. The remembered list is then empty.
20. **Closing the window.** OK, Escape (after it clears the filter, as today) and the window's
    close button close the window with all its tabs. The selected tab's settings are saved, as
    today, and the open tabs are remembered.

### Remembering the tabs

21. **What is stored.** When the window closes, the repository root of each open tab is stored,
    in tab order, each root once. A tab opened on a file, a folder or with options is stored as
    its repository root. Its paths and options are not stored.
22. **Where.** In KoopaGit's settings file, as a list in the same shape as the existing history
    lists (`Settings::history`): `LogDialog\Tabs\Path0`, `LogDialog\Tabs\Path1`, and so on. Each
    value is an absolute path. Writing the list first removes every `LogDialog\Tabs\Path<n>` key,
    so a shorter list leaves no old entries behind.
23. **Opening the window.** A launch that opens a new Log window opens a tab for each stored
    root, in order, as a whole repository with no options. It skips a root when
    `Repo::discover_including_bare` fails on it or finds a repository with a different root (the
    folder is gone, or is no longer a repository). Then the launched Log gets its tab: the
    matching one (rule 10), or a new one at the end of the row. The launched tab is selected, and
    only the selected tab loads its history when the window opens. The other tabs load when they
    are selected.

### The channel between launches

24. **The open Log window listens.** While a Log window is open (not a commit picker), its
    process listens on a local channel for the current user:
    - **Linux and macOS:** a Unix socket named `log-window.sock` in the folder of the settings
      file (`Settings::default_path()`'s parent, so `KOOPAGIT_SETTINGS` gives tests their own).
      The socket file's permissions are set to `0600`. When the path is longer than the
      platform's socket path limit, or there is no settings path, there is no channel and every
      launch opens its own window.
    - **Windows:** a named pipe `\\.\pipe\koopagit-log-window-<id>`, where `<id>` is the first 16
      hex digits of the SHA-256 of the settings file's path. The window creates it with
      `FILE_FLAG_FIRST_PIPE_INSTANCE` and `PIPE_REJECT_REMOTE_CLIENTS`, and the default security,
      which gives access to the creating user, administrators and the system.
25. **A launch.** `log::run`, before it builds a window, connects to the channel. When it
    connects, it sends one request and waits up to 5 seconds for a one-byte answer: accepted or
    refused. Accepted ends the launch with success. A refusal, a timeout, or no channel makes the
    launch open its own window and start listening itself.
26. **The request.** The bytes `koopagit-log 1` and a newline, then NUL-ended strings: the repository root,
    then the launch's command line as `Invocation::to_args()` gives it, with each `/path:` made
    absolute and without `/wait`. At most 1 MiB. Anything else is refused and the connection
    closed.
27. **The window's side.** A thread accepts connections, reads the request and hands it to the
    UI thread. The UI thread opens the tab (rules 8 and 10) and answers accepted. When the window
    is closing, the answer is refused.
28. **A stale socket.** On Linux and macOS, when a launch finds the socket file but cannot
    connect, it removes the file and listens on a new one. When listening fails because another
    launch got there first, the launch tries once more to connect and send. If that fails too, it
    opens its own window without a channel. Two launches at the same moment can therefore end in
    two windows. Each remembers its tabs on close, and the window that closes last wins.
29. **Stopping.** When the window closes, it stops listening before it saves the tabs. On Linux
    and macOS it removes the socket file.
30. **Bringing the window forward.** On Windows, the sending launch first calls
    `AllowSetForegroundWindow(ASFW_ANY)`, so the window may take the foreground. The window
    un-minimizes and calls winit's `focus_window`. On Linux with Wayland the compositor decides.
    It may only mark the window as wanting attention.

## Design

### Code layout

- **`crates/koopagit-dialogs/src/logtabs.rs`** (new): the tab model, with no window and no
  platform code, so it can be tested on its own:
  - `LogTab`: repository root, the paths given (absolute), the invocation, and the kept view
    (filter text, current commit id).
  - The label (rule 3), matching (rule 10), the remembered list's read, write and restore filter
    (rules 21 to 23, with the repository check passed in as a function so tests need no
    repository).
  - The next selected tab after a close (rule 18).
- **`crates/koopagit-dialogs/src/logchannel/`** (new): the channel of rules 24 to 30.
  `mod.rs` holds the request's encoding and decoding, the client (`send`) and the server
  (`listen`, returning a handle that stops it on drop). `unix.rs` and `windows.rs` hold the
  socket and the pipe, behind `cfg(unix)` and `cfg(windows)`, as `gitrun/unix.rs` and
  `gitrun/windows.rs` do.
- **`crates/koopagit-dialogs/src/log.rs`**:
  - `build(ctx)` splits into creating the window and `bind(&LogDialog, &mut Context, view)`,
    which ties the window to one tab's repository and returns a `Binding`. The `Binding` owns
    what the tab started (its workers, its `Finish`) and a shared "live" flag.
  - Every deferred callback of a binding (`background` job `done`, `spawn_launcher_then` done,
    `slint::Timer` single shots, worker results) checks the live flag before it touches the
    window. Unbinding clears the flag, runs `Finish`, and drops the binding.
  - `bind` first sets every window property that a tab owns back to its default, so nothing of
    the left tab stays on screen: the rows, the details, the file list and its columns, the
    diff, the notice bar, the ref label, the dates, the filter and its error, the jump text, the
    status line, the loading and statistics state, and the enabled states. The plan lists the
    properties from `log.slint`.
  - `run(ctx)`: the commit picker path is unchanged and shows no tab row. Otherwise it tries
    `logchannel::send`, then starts listening, builds the tab list (rule 23), binds the selected
    tab, binds the tab row's callbacks, and runs the window. On close: stop listening, unbind
    (saves the tab's settings), write the remembered list, save.
  - `open_for_test` and its siblings keep working as today: one window bound to one repository,
    with the tab row hidden. A new `#[doc(hidden)] open_tabs_for_test(roots, settings)` opens the
    tabbed window without the channel, for the live tests.
- **`crates/koopagit-ui/ui/log.slint`**:
  - `export struct LogTabView { label: string }`.
  - `in property <[LogTabView]> tabs`, `in-out property <int> current-tab`,
    `in property <bool> tabs-visible: false` (the default keeps the picker and today's tests as
    they are).
  - `callback tab-selected(int)`, `callback tab-closed(int)`, `callback open-repository()`.
  - The tab row as the first child of the main `VerticalBox`, shown when `tabs-visible` is true,
    drawn from `Theme` tokens: the selected tab uses `Theme.surface` in the modern themes and
    `Palette.background` in Classic, with a `Theme.border` outline open at the bottom and
    `Theme.panel-radius` (at least 4 px) on its top corners. Other tabs are transparent with
    `Theme.hover` under the mouse and `Theme.muted` text. The `×` is a small flat button that
    shows `Theme.hover` under the mouse. The row's bottom edge is a 1 px `Theme.border` line.
- **`crates/koopagit-dialogs/src/lib.rs`**: `window_title_in(root, path, dialog)`, which uses the
  `DialogTitles` mode with the given repository root instead of the launcher's. The Log uses it
  for its title. `window_title` is unchanged for every other dialog.
- **`crates/koopagit-dialogs/Cargo.toml`**: the `windows-sys` features the named pipe and
  `AllowSetForegroundWindow` need (`Win32_Storage_FileSystem`, `Win32_System_Pipes`,
  `Win32_System_IO`, `Win32_UI_WindowsAndMessaging`, and any the plan finds missing). No new
  crate. `sha2` is already a dependency.
- **`crates/koopagit-proc`**: no change. `dispatch` still calls `log::run(ctx)`, and the handoff
  happens there.

### Docs

`docs/divergences.md`, one row in the "Log, RefLog, Browse References, Reset" table, after
"Fetch, Pull and Push buttons":

| Area | TortoiseGit | KoopaGit | Reason |
|---|---|---|---|
| Log tabs | One Log dialog per repository; each Show Log opens a new dialog. | The Log window has a row of tabs, one repository per tab, each with `×`, and `+` to open another repository. `koopagit log` and Show Log add a tab to the Log window that is already open and end at once, also with `/wait`. Switching tabs reloads the other repository's history and keeps its filter text and current commit. Closing the last tab closes the window. The open tabs' repositories are remembered in `LogDialog\Tabs\Path<n>` and opened again with the next Log window, skipping folders that are no longer repositories. The commit picker (`/outfile:`) has no tabs. | Several repositories in one window; added at the user's request (#177). |

## Testing

- **`logtabs` unit tests:** labels (whole repository, bare, one path, several paths); matching
  (same root and no paths match; a different path, a `/range` or another option does not;
  `/wait` and `/bkpath` are ignored); the remembered list written and read back, a shorter list
  leaving no old keys, duplicate roots stored once, missing roots skipped; the tab selected
  after closing the selected tab, a tab to its left, and the last tab in the row.
- **`logchannel` tests:** the request's encoding and decoding round trip, and a wrong version, a
  missing NUL and an oversized request are refused. On Linux, macOS and Windows (CI runs Ubuntu,
  Windows and macOS): with a temporary `KOOPAGIT_SETTINGS`, a listener receives a sent request
  and the sender gets accepted; with no listener, `send` reports that no window is open; on
  Unix, a stale socket file is replaced; a dropped listener removes its socket file.
- **Live tests** (`crates/koopagit-dialogs/tests/log_tabs_live.rs`, the testing backend, as
  `log_live.rs` does):
  - two repositories open as two tabs; the tab row shows both labels and the launched tab is
    selected;
  - after switching to the second tab and the load finishing, the rows, ref label and title are
    those of a Log opened on the second repository alone;
  - a switch started while the first tab's history is still loading ends with the second tab's
    rows only;
  - after switching back, the kept filter text is in the filter box and the kept commit is the
    current row;
  - after a switch, the number of live result sinks (`worker::live_sinks`) is that of one bound
    tab;
  - closing the selected tab selects its neighbour, closing the last tab closes the window, and
    the remembered list matches the open tabs at close;
  - the commit picker (`/outfile:`) shows no tab row.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass on the
  workspace.

## To-dos

None.

## Decisions

### Decision 1: How does a repository get a new tab?

- **A `+` in the tab row, and a second launch adds a tab.** `+` picks a folder. `koopagit log`
  and Show Log add a tab to the open window, which needs a new channel between processes.
- **Only a `+` in the tab row.** Every launch still opens its own window.
- **Only a second launch.** No folder picker in the window.

**Recommended:** a `+` and a second launch.
**Chosen:** a `+` and a second launch.
**Why:** a person answered so. With both, the file managers' Show Log fills one window, and a
repository that no file manager is open on can still get a tab.

### Decision 2: What happens when the last tab closes?

- **The window closes.** The remembered list is then empty.
- **The window stays open and empty**, with a short text and an Open Repository button.

**Recommended:** the window closes.
**Chosen:** the window closes.
**Why:** a person answered so. The Log has nothing to show without a repository, and every
control would have to handle an empty window.

### Decision 3: How does switching tabs work?

- **One window, set up again for the other repository.** The window never moves. The other
  repository's history loads again. The tab keeps its filter text and current commit.
- **Each tab its own hidden window, shown in place of the current one.** Switching is instant
  and keeps everything, but on Linux with Wayland the window can jump on the screen, because
  KoopaGit cannot place windows there.

**Recommended:** one window, set up again.
**Chosen:** one window, set up again.
**Why:** a person answered so. Slint cannot put two `LogDialog`s in one window, so a real tab
row needs the one window to change repository. This keeps the window still on every system.

### Decision 4: Which tabs open with a new Log window?

- **The remembered tabs, plus the launched repository.** The launched tab is selected.
- **The remembered tabs only for a launch without a path.**

**Recommended:** the remembered tabs, plus the launched repository.
**Chosen:** the remembered tabs, plus the launched repository.
**Why:** a person answered so. It is what the issue asks: reopening the Log restores the tabs.

### Decision 5: Is the tab row shown with one tab?

- **Always.** The `+` is always there.
- **Only with two or more tabs.**

**Recommended:** always.
**Chosen:** always.
**Why:** a person answered so. Without the row, one repository would give no way to open a
second one from the window.

### Decision 6: What is remembered for a tab?

- **The repository root only.** A restored tab shows the whole repository.
- **The root, the paths and the options.** A restored tab is the same view as before.

**Recommended:** the repository root only.
**Chosen:** the repository root only.
**Why:** the issue speaks of repositories, one per tab. Paths and options such as
`/range:old..HEAD` after a pull are one-time views. Restoring them would fill the row with old
views that no longer mean much.

### Decision 7: When does a launch select an open tab instead of adding one?

- **Same root, same paths and same options.** Otherwise a new tab.
- **Same root only.** The open tab is selected and the launch's paths and options are dropped.

**Recommended:** same root, same paths and same options.
**Chosen:** same root, same paths and same options.
**Why:** many dialogs open the Log with a purpose: a file's history, a pull's new commits
(`/range`), a revision (`/endrev`). Dropping those would show the wrong thing. A plain
`koopagit log` in an open repository still selects its tab.

### Decision 8: What is the channel between launches?

- **A Unix socket in the settings folder, and a named pipe on Windows.** Standard library sockets
  on Linux and macOS, and `windows-sys` on Windows, which the crate already uses. Keyed by the
  settings file, so tests and separate profiles stay apart.
- **A new crate for local sockets.** One API for all systems, at the cost of a dependency.
- **A lock file and a request folder that the window polls.** No sockets, but slower and harder
  to get right when a window ends without cleaning up.

**Recommended:** a Unix socket and a named pipe.
**Chosen:** a Unix socket and a named pipe.
**Why:** both are small with what the workspace already has. The named pipe's
`FILE_FLAG_FIRST_PIPE_INSTANCE` makes "who listens" exact on Windows, and the socket's stale-file
rule covers a crashed window on Linux and macOS.

### Decision 9: Where does the handoff happen?

- **In `log::run`, after the launcher's checks.** The launch has found the repository, so it
  sends an absolute root and absolute paths.
- **In the launcher, before it detaches.** The terminal would return a little earlier, but the
  launcher would need the Log's rules and would send paths before the git checks.

**Recommended:** in `log::run`.
**Chosen:** in `log::run`.
**Why:** it keeps `koopagit-proc` unchanged and all the Log's rules in `koopagit-dialogs`. The
git checks and error messages stay as they are for every launch.

### Decision 10: How does the Log stop the left tab's work from reaching the window?

- **A live flag per binding, checked by every deferred callback, and the binding's workers
  dropped.** `bind` also resets the tab's window properties first.
- **Reuse the existing request numbers only.** Each worker already drops stale results, but
  `background` jobs, timers and launched dialogs have no such check.

**Recommended:** a live flag per binding.
**Chosen:** a live flag per binding.
**Why:** it covers every kind of deferred work with one rule. The live tests check it: a switch
during a load, and the number of live result sinks after a switch.

### Decision 11: How do the tabs look?

- **Tabs in a row at the top, the selected one raised and joined to the window, `×` on each,
  `+` at the end.** Drawn from the `Theme` tokens, so Classic, Light and Dark each look right.
- **The std `TabWidget`.** Its tabs have no close button, and it expects each tab to hold its
  own content.

**Recommended:** a tab row drawn from the `Theme` tokens.
**Chosen:** a tab row drawn from the `Theme` tokens.
**Why:** the issue asks for an `×` on each tab, and the one Log view sits below the row for
every tab. The preview shows the row in the Light theme.
