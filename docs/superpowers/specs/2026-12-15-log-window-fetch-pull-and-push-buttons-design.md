# Log window: Fetch, Pull and Push buttons

Issue: #175

## Goal

The Log window (`/command:log`) has three buttons: **Fetch...**, **Pull...** and **Push...**.
Each opens the dialog that its launcher command opens (`/command:fetch`, `/command:pull`,
`/command:push`) for the Log's repository. When that dialog's process ends, the Log reloads its
history, as the Refresh button does.

TortoiseGit's Log dialog has no such buttons. This is an addition the user asked for, and it is
recorded in `docs/divergences.md`.

## What is there today

- **The Log window.** `crates/koopagit-ui/ui/log.slint` lays it out. Its rows, from the top:
  the ref label with the From/To dates and the filter box; the **Jump** row (`Jump:` text box,
  the jump type, `▲` and `▼`, then an empty stretch to the right edge); the commit list, message,
  file list and diff column; the notice bar and status line; and the bottom bar (`Show Whole
  Project`, `All Branches`, a stretch, then `Refresh`, `Statistics`, `Walk Behavior`, `View`,
  `Diff`, `OK`). The window's `min-width` is 680 px.
- **The Log's logic.** `crates/koopagit-dialogs/src/log.rs`, `run` and the setup after it. The
  `reload` closure (bound to `on_refresh`) reloads the history on the history worker. The setup
  knows whether the repository is bare (`setup.bare`, `repo.is_bare()`), and `workdir` is the
  repository's root.
- **Opening other dialogs.** The Log opens every other dialog through a new launcher process:
  `spawn_launcher` in `crates/koopagit-dialogs/src/lib.rs`. The commit menu's `F&etch...` and
  `&Pull...` entries already do this with `/command:fetch /path:<workdir>` and
  `pull_invocation(workdir)` (`crates/koopagit-dialogs/src/logactions.rs`).
- **Refresh after a launched dialog.** `spawn_launcher_then(invocation, done)` in `lib.rs` starts
  the launcher with `/wait` and runs `done` on the UI thread when that process exits. The Working
  Tree dialog uses it to refresh after its Commit button's dialog closes
  (`crates/koopagit-dialogs/src/workingtree.rs`).
- **The dialogs.** `crates/koopagit-dialogs/src/pullfetch.rs` (Pull and Fetch, with their
  progress window and post-actions) and `crates/koopagit-dialogs/src/push.rs`. With `/wait`, the
  launcher runs the dialog and its progress window in its own process, and exits when they close.

## Behaviour

1. **Three buttons.** The Jump row gets three buttons at its right end, after the stretch, in
   this order: `Fetch...`, `Pull...`, `Push...`. The labels match the Log's own menu entries
   (`F&etch...`, `&Pull...`) and the post-action buttons (`Push...`, `Pull...`), without the
   access-key `&`.
2. **What each opens.** A click starts the launcher with one invocation, and nothing else:
   - `Fetch...`: `/command:fetch /path:<workdir>`
   - `Pull...`: `/command:pull /path:<workdir>` (the existing `pull_invocation`)
   - `Push...`: `/command:push /path:<workdir>`

   `<workdir>` is the Log's repository root, even when the Log was opened on a subfolder or a
   file. No remote, branch or other key is passed, so each dialog picks its defaults exactly as
   when it is started from the shell menu.
3. **Refresh when it ends.** Each click goes through `spawn_launcher_then`. When the launched
   process exits, however it ended (finished, failed or cancelled), the Log runs the same reload
   as its Refresh button. When the Log window is already closed, nothing happens.
4. **The Log stays usable.** The launched dialog is a separate window in a separate process. The
   Log does not block, and a person may click a button again while a dialog is open. Each launched
   process refreshes the Log when it exits.
5. **Chained dialogs.** A dialog that the launched dialog starts in turn (for example the
   `Pull...` post-action of the Fetch progress window) runs in its own launcher process. The Log
   does not wait for it and does not refresh when it ends. The Refresh button and F5 still do.
6. **Bare repositories.** `Pull...` is disabled when the Log's repository is bare, because
   `git pull` needs a working tree. `Fetch...` and `Push...` stay enabled.
7. **When the launcher cannot start.** `spawn_launcher_then` reports on stderr and does not
   refresh, as for every other dialog the Log opens.

## Changes

- `crates/koopagit-ui/ui/log.slint`: three `Button`s at the right end of the Jump row; three
  callbacks (`fetch-clicked`, `pull-clicked`, `push-clicked`); an `in property <bool>
  pull-enabled` (default `true`) that the `Pull...` button's `enabled` follows.
- `crates/koopagit-dialogs/src/log.rs`: set `pull-enabled` to `!bare` at setup; bind the three
  callbacks. Each builds its invocation from `workdir` and calls `spawn_launcher_then` with a
  `done` that upgrades a weak handle to the dialog and invokes its refresh.
- `crates/koopagit-dialogs/src/logactions.rs` (or `log.rs`): one small public function that
  builds the invocation for each of the three buttons from `workdir`, so tests can check it
  without starting a process. `Pull...` reuses `pull_invocation`.
- `docs/divergences.md`: one row in the "Log, RefLog, Browse References, Reset" table:

  | Area | TortoiseGit | KoopaGit | Reason |
  |---|---|---|---|
  | Fetch, Pull and Push buttons | The Log dialog has no Fetch, Pull or Push buttons. Fetch, Pull and Push are entries of the commit menu. | The Jump row has `Fetch...`, `Pull...` and `Push...` buttons. Each opens the same dialog as `/command:fetch`, `/command:pull` or `/command:push` for the Log's repository, and the Log reloads when that dialog's process ends. `Pull...` is disabled in a bare repository. | Quick access to syncing from the Log; added at the user's request. |

## Testing

- **Invocations.** A unit test checks that the function from "Changes" builds
  `/command:fetch`, `/command:pull` and `/command:push`, each with `/path:<workdir>` and no other
  key.
- **Pull in a bare repository.** A live test opens the Log with `open_for_test` on a bare
  repository and checks that `pull-enabled` is false. Another opens it on a normal repository and
  checks that it is true.
- **Refresh on exit.** `spawn_launcher_then` already exists and is used by the Working Tree
  dialog. The build checks by hand, or with a test that does not start a real launcher, that the
  `done` callback reloads the Log.
- The workspace's `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` pass.

## To-dos

None.

## Decisions

### Decision 1: Where do the three buttons sit?

- **At the right end of the Jump row.** That row ends in an empty stretch, so the buttons fit
  without widening the window.
- **In the bottom bar, before `Refresh`.** The bottom bar is where the Log's other buttons are.
  It already holds two check boxes and six buttons, and three more would push its minimum width
  past the window's 680 px `min-width`.
- **In a new toolbar row.** Costs a row of height for three buttons.

**Recommended:** at the right end of the Jump row.
**Chosen:** at the right end of the Jump row.
**Why:** the row has free space, the buttons stay visible at the window's smallest size, and the
bottom bar and the window's minimum size stay as they are.

### Decision 2: How does a button open its dialog?

- **A new launcher process, with `spawn_launcher_then`.** The same way the Log opens every other
  dialog, with a callback when the process exits.
- **In the Log's own process.** Call the dialog code from `pullfetch.rs` and `push.rs` directly.

**Recommended:** a new launcher process.
**Chosen:** a new launcher process.
**Why:** it opens exactly what the launcher command opens, keeps the Log responsive, matches the
commit menu's Fetch and Pull entries, and a crash in the sync dialog cannot close the Log.

### Decision 3: When does the Log refresh?

- **When the launched process exits, however it ended.**
- **Only when the process exits with success.**

**Recommended:** whenever it exits.
**Chosen:** whenever it exits.
**Why:** a failed or cancelled pull can still have fetched refs, and a reload is cheap and runs
on the history worker.

### Decision 4: What does a button pass to its dialog?

- **Only `/path:<workdir>`.** Each dialog chooses its remote and branch as from the shell menu.
- **The selected commit's branch as well.** As the commit menu's `Push` entry does.

**Recommended:** only `/path:<workdir>`.
**Chosen:** only `/path:<workdir>`.
**Why:** the issue asks for "the same dialog its launcher command opens". The selection-based
`Pus&h "<branch>"...` entry already exists in the commit menu.

### Decision 5: What happens to `Pull...` in a bare repository?

- **Disabled.** `git pull` always fails without a working tree.
- **Enabled.** As the commit menu's `&Pull...` entry is today, and the dialog shows git's error.

**Recommended:** disabled.
**Chosen:** disabled.
**Why:** a button that can only fail should not invite a click, and the Log already knows
whether the repository is bare.
