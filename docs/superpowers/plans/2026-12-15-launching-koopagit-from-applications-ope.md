# Task plan: Launching KoopaGit from Applications opens a landing page

**Goal:** opening KoopaGit as an app (macOS `KoopaGit.app`, the Windows Start Menu, a Linux app
launcher) shows a landing page that lists recent repositories and opens one's Log.

**Spec:** `docs/superpowers/specs/2026-12-15-launching-koopagit-from-applications-ope-design.md`

## Drift

- The Classic theme's `Theme.hover` is `transparent`, so a row drawn with it shows no hover in
  Classic. Point 3 asks for a highlight while the pointer is over an entry. The landing page uses
  `Theme.hover` in the modern themes and `Theme.highlight` in Classic.
- The spec names the window's close callback `close()`. In Slint that shadows the window's
  built-in `close` function and the build warns, so the callback is `close-window()`.
- Otherwise the tree matches the spec's "What is there today": `effective_args` takes one
  closure, `Settings::push_history` is the only history writer, `install.ps1` has two shortcuts,
  `install.sh` writes no desktop entry, and the host shows `showHelp()` on a normal launch.

## Global constraints

- Command name `welcome`, `Needs::Nothing`, not in `NO_GIT`. Window title `KoopaGit`.
- Stored list: key `History\RecentRepositories`, name `path`, at most 20, most recent first.
- Recorded path is `Repo::workdir()`. Non-UTF-8 paths are not recorded. Paths compare as exact
  strings. Nothing is written when the path is already first. A failed save goes to stderr only.
- Window 560 × 440 px by default, resizable, at least 400 × 300 px. Icon `images/koopagit.png`
  at 48 px.
- Copy, verbatim: `Recent repositories`; `Open repository...` (Alt+O); `Close`; `Remove`;
  `No recent repositories yet. Repositories you open in KoopaGit appear here.`;
  `The folder <path> no longer exists.`; `No valid git repository found.`; picker title
  `Open repository`; the macOS note text from spec point 2;
  host alert `KoopaGit could not start: <error>`.
- Bare `koopagit`: `log` inside a repository; `welcome` outside one when stderr is not a
  terminal; usage text otherwise.
- `after_help` sentence: `Run 'koopagit' without arguments inside a repository to open its
  log, or 'koopagit welcome' to open recent repositories.`
- Desktop entry, icon path, shortcut name and description as spec points 15 and 16 give them.

## File list

- `crates/koopagit-core/src/settings.rs`: gains `set_history`; `push_history` rebuilt on it.
- `crates/koopagit-core/src/recent.rs` (new): the recent list's rules (`list`, `record`,
  `remove`, `prune`, `KEY`, `NAME`, `MAX`).
- `crates/koopagit-core/src/lib.rs`: declares `recent`.
- `crates/koopagit-proc/src/main.rs`: `welcome` command, `records_recent`, recording in the
  repository arm and in `run_per_root`, the two-closure `effective_args`.
- `crates/koopagit-proc/src/cli.rs`: the `welcome` subcommand and the new `after_help` sentence.
- `crates/koopagit-dialogs/src/welcome.rs` (new): the landing page's Rust side and `row`.
- `crates/koopagit-dialogs/src/lib.rs`: declares `welcome`.
- `crates/koopagit-ui/ui/welcome.slint` (new): `WelcomeDialog` and its row struct.
- `crates/koopagit-ui/ui/dialogs.slint`: exports `WelcomeDialog` and `RecentRow`.
- `integrations/macos/Host/main.swift`: `openWelcome()` replaces `showHelp()`.
- `install.ps1`: the `KoopaGit.lnk` shortcut first in `$Shortcuts`.
- `install.sh`: the desktop entry and icon in `install_linux`, their removal in
  `uninstall_linux`, and the new `next_steps` line.
- `scripts/package-release.sh`: copies and checks `assets/logo/koopagit-logo.svg` for Linux.
- `docs/divergences.md`, `README.md`, `integrations/macos/README.md`: the doc changes the spec's
  Docs section lists.

## Tasks

### Task 1: the recent-repositories list

Deliverable: a tested `koopagit_core::recent` module that keeps the list in `settings.ini`.
Spec: points 10 to 13, Design (`recent.rs`, `set_history`), Tests for `recent.rs` and
`settings.rs`. Files: `settings.rs`, `recent.rs`, `lib.rs`.
Interfaces: `Settings::set_history(&mut self, key: &str, name: &str, items: &[String])`;
`recent::list(&Settings) -> Vec<PathBuf>`; `recent::record(&mut Settings, &Path) -> bool`;
`recent::remove(&mut Settings, &Path) -> bool`;
`recent::prune(&mut Settings, impl Fn(&Path) -> bool) -> bool`; constants `KEY`, `NAME`, `MAX`.

### Task 2: recording in the launcher

Deliverable: every command that needs a repository and finds one records it before its dialog
opens, including each root of a multi-root Push or Pull.
Spec: point 9, point 11 (failed save on stderr), Design (`records_recent`, the `(_, Some(repo))`
arm, `run_per_root`), Decision 4, the `records_recent` test. Files: `koopagit-proc/src/main.rs`.
Interfaces: `fn records_recent(needs: Needs) -> bool` and a helper that records and saves one
repository path, reporting a failed save on stderr.

### Task 3: the landing page and the welcome command

Deliverable: `koopagit welcome` and `/command:welcome` open the landing page, and the bare
command outside a repository without a terminal opens it too.
Spec: points 1 to 8 and 17, Design (`main.rs` `COMMANDS`/`dispatch`/`effective_args`, `cli.rs`,
`welcome.rs`, `welcome.slint`), Decisions 2, 3, 6, 7, 8 (the note), 9, the Tests for `main.rs`,
`cli.rs` and `welcome.rs`, and the divergences rows "Landing page" and "Subcommand syntax" plus
the README paragraph and example line.
Files: `main.rs`, `cli.rs`, `welcome.rs`, `koopagit-dialogs/src/lib.rs`, `welcome.slint`,
`dialogs.slint`, `docs/divergences.md`, `README.md`.
Interfaces: `koopagit_dialogs::welcome::run(Settings) -> DialogResult<i32>`;
`effective_args(args, in_repository, on_terminal)`.

### Task 4: the app launchers on macOS, Windows and Linux

Deliverable: opening `KoopaGit.app`, the Start Menu's **KoopaGit** shortcut and the Linux desktop
entry each open the landing page.
Spec: points 14 to 16, Design (`main.swift`), Decisions 1 and 8 (the alert goes), the Docs rows
"App launchers" and "Installer", the macOS README line, and the shellcheck/PSScriptAnalyzer test
line. Files: `main.swift`, `install.ps1`, `install.sh`, `scripts/package-release.sh`,
`docs/divergences.md`, `integrations/macos/README.md`.
Checks: `xcrun swiftc -typecheck` on the host, `shellcheck` on the two shell scripts when it is
installed, and a scratch run of the desktop-entry writer's escaping.

## Spec coverage

Points 1 to 8 and 17: Task 3. Points 9 and 11's save rule: Task 2. Points 10 to 13: Task 1.
Points 14 to 16: Task 4. Docs: Tasks 3 and 4. Tests: each task carries its own. To-dos: none.
