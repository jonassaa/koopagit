# Launching KoopaGit from Applications opens a landing page with recent repositories

Issue: #178

## Goal

Opening KoopaGit as an app shows a window instead of nothing. This covers `/Applications` or
Launchpad on macOS, the Start menu on Windows and the app launcher on Linux. The window is a
landing page. It lists the repositories KoopaGit opened recently, and one click on an entry opens
that repository's Log window. Its "Open repository..." button picks a folder and opens the Log
window of the repository in it.

TortoiseGit has no landing page. This is a user-requested feature, recorded in
`docs/divergences.md`.

## What is there today

- **macOS.** `KoopaGit.app`'s main executable is the Finder Sync host
  (`integrations/macos/Host/main.swift`). `Info.plist` sets `LSUIElement`. Opened by a request
  file or by `KoopaGit invoke ...`, the host runs `koopagit-shell invoke` and exits. Launched
  normally, `applicationDidFinishLaunching` shows an alert (`showHelp`) that explains how to
  turn on the Finder extension and where the watched folders are configured, and then exits.
  No KoopaGit window opens.
- **Windows.** `install.ps1` writes a `KoopaGit` Start Menu folder with two shortcuts to
  `koopagit-proc.exe` (`$Shortcuts`): **Settings** (`/command:settings`) and **About KoopaGit**
  (`/command:about`). Uninstall removes the shortcuts named in `$Shortcuts`.
- **Linux.** `install.sh` installs the programs, the `koopagit` link and the Nautilus extension.
  It writes no desktop entry, so no app launcher lists KoopaGit. The release archive
  (`scripts/package-release.sh`) has no icon file for one.
- **The launcher.** Since #176, `effective_args` in `crates/koopagit-proc/src/main.rs` turns an
  empty argument list into `log` inside a repository. Outside a repository clap prints the
  usage text to the terminal and exits with status 2 (#176, Decision 1). Started from a GUI
  launcher, the current folder is usually the home folder, so nothing would open.
- **Stored lists.** `Settings::history` and `Settings::push_history`
  (`crates/koopagit-core/src/settings.rs`) keep most-recent-first lists in `settings.ini` as
  `<key>\<name>0`, `<key>\<name>1`, ..., as TortoiseGit's `CHistoryCombo` does.
- **Folder picker.** `koopagit_dialogs::pick::folder(title, start)` opens the native picker.
- **Log tabs (#177)** have not landed. The Log window has no tabs and no empty state.

## Behaviour

### The landing page

1. **The command.** `koopagit welcome` and `koopagit-proc /command:welcome` open the landing
   page. It needs no repository (`Needs::Nothing`). It runs the git check like other commands,
   so a missing git shows the "git not found" prompt first. The window title is `KoopaGit`.
2. **Layout.** From top to bottom:
   - the KoopaGit icon (`images/koopagit.png`, 48 px) and the heading `KoopaGit`;
   - the label `Recent repositories`;
   - the list of recent repositories, which scrolls when it is longer than the window;
   - on macOS only, a note in small text: `Finder badges and menus need the KoopaGit Finder
     extension. Turn it on in System Settings → General → Login Items & Extensions. Badges
     appear inside the folders listed in ~/.config/koopagit/finder-roots, or in your home folder
     when that file is missing.`;
   - a row of buttons: `&Open repository...` on the left and `Close` on the right.

   The window is 560 × 440 px by default, can be resized, and is at least 400 × 300 px.
3. **A list entry** shows the folder's name in bold on the first line and the full path in a
   dimmer colour on the second line. For a path with no folder name (a drive root), the first
   line is the full path. Each entry has a `Remove` button at its right end. The entry is
   highlighted while the pointer is over it.
4. **Opening an entry.** A single click on an entry, outside its `Remove` button, opens that
   repository's Log window and closes the landing page. The Log starts as a separate launcher
   process (`spawn_launcher` with `Invocation::new("log")` and the entry's path). When the
   folder no longer exists at the time of the click, the entry is removed from the list and
   from `settings.ini`. A message box then says `The folder <path> no longer exists.`, and the
   landing page stays open.
5. **Removing an entry.** `Remove` takes the entry out of the list and out of `settings.ini` at
   once. Nothing asks for confirmation. The folder itself is not touched.
6. **Open repository...** opens the native folder picker, titled `Open repository`. Cancelling
   it does nothing. For a picked folder, the page looks for a repository the way `koopagit log`
   does (`Repo::discover_including_bare`). When there is one, the page opens its Log, with
   `Repo::workdir()` as the path, and closes. When there is none, a message box says
   `No valid git repository found.` (the launcher's text for the same case), and the landing
   page stays open.
7. **Empty list.** With no entries, the list area shows
   `No recent repositories yet. Repositories you open in KoopaGit appear here.`
8. **Keys.** Alt+O presses `Open repository...`. Escape and `Close` close the window.

### The recent-repositories list

9. **What is recorded.** Each time the launcher runs a command that needs a repository
   (`Needs::WorkingTree` or `Needs::WorkingTreeOrBare`) and finds one, it records that
   repository before the dialog opens. This covers the Log and every other dialog opened on a
   repository: Commit, Push, Diff from the shell menu, and so on. The recorded path is
   `Repo::workdir()`: the working tree's root, or the repository folder of a bare repository.
   Push and Pull over several roots (`run_per_root`) record each root they run for.
   Commands that need no repository (`about`, `clone`, `settings`, `welcome`, ...) record
   nothing.
10. **Where it is stored.** In `settings.ini`, as a history list with the key
    `History\RecentRepositories` and the name `path`: `History\RecentRepositories\path0` is the
    most recent. A path that is not valid UTF-8 is not recorded.
11. **Order and size.** Recording moves the path to the front, removes an older copy of it, and
    keeps at most 20 entries. When the path is already the first entry, nothing is written to
    disk. A failed save is reported on stderr and never stops the dialog.
12. **Reading.** The list is read most-recent-first. Empty values and later copies of the same
    path are skipped, so two launchers that save at the same moment cannot show an entry twice.
13. **Missing folders.** When the landing page opens, every entry whose folder no longer exists
    is dropped from the list and from `settings.ini`. A folder exists when `Path::is_dir` is
    true for it.

### How each platform reaches the landing page

14. **macOS.** The host keeps `LSUIElement` and all of its request-file handling. Launched
    normally (no request file and no `invoke` argument), it now starts the bundled
    `Contents/MacOS/koopagit-proc` with the single argument `/command:welcome`. It waits for that
    process, which returns at once because it starts a detached copy, and then exits. When
    `koopagit-proc` cannot start, the host shows an alert with the title `KoopaGit` and the text
    `KoopaGit could not start: <error>`. The old help alert (`showHelp`) is removed. Its text
    moves to the macOS note on the landing page (point 2).
15. **Windows.** `install.ps1` adds a first shortcut to `$Shortcuts`: `KoopaGit.lnk`, with the
    arguments `/command:welcome` and the description `Open KoopaGit`. The Start Menu folder then
    holds **KoopaGit**, **Settings** and **About KoopaGit**. Uninstall removes it like the
    other two, because it is in `$Shortcuts`.
16. **Linux.** `install.sh` (`install_linux`, for a new install and for an update) writes
    `${XDG_DATA_HOME:-$HOME/.local/share}/applications/koopagit.desktop`:

    ```ini
    [Desktop Entry]
    Type=Application
    Name=KoopaGit
    Comment=Open a recent git repository
    Exec="<programs>/koopagit-proc" /command:welcome
    Icon=koopagit
    Terminal=false
    Categories=Development;RevisionControl;
    ```

    `<programs>` is the folder of the installed `koopagit-proc` (`$programs` in
    `install_linux`). Inside the quotes, `"`, `` ` ``, `$` and `\` are escaped with a backslash, as
    the desktop entry specification asks, and each `\` is then written as `\\`. It also copies the
    logo to `${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/scalable/apps/koopagit.svg`,
    runs `update-desktop-database -q` on the applications folder when that program exists, and
    refreshes the icon cache as the uninstall already does (`gtk-update-icon-cache -q -t`).
    The logo comes from `$(files_root)/assets/logo/koopagit-logo.svg`.
    `scripts/package-release.sh` copies `assets/logo/koopagit-logo.svg` into the
    `linux-x86_64` archive at the same relative path and lists it among the files the archive
    must hold. `uninstall_linux` removes both files and says so, as it does for the emblems.
    `next_steps` gains the line `Open KoopaGit from your app launcher to see recent
    repositories.`
17. **No arguments without a terminal.** `koopagit` with no arguments, outside a repository, and
    with standard error not connected to a terminal, opens the landing page. This is the case of
    a launcher or a desktop entry that runs the bare command. With a terminal, it prints the
    usage text as #176 decided. Inside a repository it opens the Log, as #176 decided, with or
    without a terminal.

## Design

- **`crates/koopagit-core/src/recent.rs`** (new, no GUI): the list's rules, on top of
  `Settings`.

  ```rust
  pub const KEY: &str = r"History\RecentRepositories";
  pub const NAME: &str = "path";
  pub const MAX: usize = 20;
  /// Most recent first, without empty values or repeated paths.
  pub fn list(settings: &Settings) -> Vec<PathBuf>;
  /// Puts `repo` first. False when nothing changed (already first, or not UTF-8).
  pub fn record(settings: &mut Settings, repo: &Path) -> bool;
  /// Takes `repo` out of the list. False when it was not there.
  pub fn remove(settings: &mut Settings, repo: &Path) -> bool;
  /// Drops every entry for which `exists` is false. False when none was dropped.
  pub fn prune(settings: &mut Settings, exists: impl Fn(&Path) -> bool) -> bool;
  ```

  Paths compare as exact strings. `Settings` gains
  `set_history(&mut self, key, name, items: &[String])`, which replaces a whole history list;
  `push_history` is rewritten on top of it, with unchanged behaviour.
- **`crates/koopagit-proc/src/main.rs`.**
  - `COMMANDS` gains `("welcome", Needs::Nothing)`. It is not in `NO_GIT`.
  - `dispatch` gains `("welcome", _) => d::welcome::run(Settings::load_default())`.
  - `effective_args` gains a second check:

    ```rust
    fn effective_args(
        args: Vec<OsString>,
        in_repository: impl FnOnce() -> bool,
        on_terminal: impl FnOnce() -> bool,
    ) -> Vec<OsString>
    ```

    An empty list gives `["log"]` when `in_repository()` is true, `["welcome"]` when
    `on_terminal()` is false, and the empty list otherwise. `on_terminal` is called only for an
    empty list outside a repository. A non-empty list calls neither. `main` passes
    `|| std::io::stderr().is_terminal()`, because clap prints the usage text to stderr.
  - A small function `fn records_recent(needs: Needs) -> bool` is true for `WorkingTree` and
    `WorkingTreeOrBare`. In the `(_, Some(repo))` arm, before `Context` is built, the launcher
    calls `recent::record(&mut settings, repo.workdir())` when `records_recent(needs)` is true,
    and saves when it returns true. `run_per_root` records and saves each root the same way.
- **`crates/koopagit-proc/src/cli.rs`.** `SPECS` gains
  `spec("welcome", "Show the landing page with recent repositories", None, &[])`, in
  alphabetical order. The `after_help` paragraph about the bare command becomes:
  `Run 'koopagit' without arguments inside a repository to open its log, or 'koopagit welcome'
  to open recent repositories.`
- **`crates/koopagit-dialogs/src/welcome.rs`** (new): `pub fn run(settings: Settings) ->
  DialogResult<i32>`. It loads the list, prunes missing folders (and saves when something was
  dropped), fills the rows, and wires the callbacks of points 4 to 8. It always exits with 0.
  A pure function `fn row(path: &Path) -> (String, String)` gives the bold name and the full
  path of one entry. Saves after `Remove` and after a pruned click go through
  `Settings::save`, so only the list's keys are written.
- **`crates/koopagit-ui/ui/welcome.slint`** (new): `WelcomeDialog inherits KoopaWindow`, built
  from the same pieces as the other windows (`DialogKeys`, `Theme`, `Colors`,
  `std-widgets.slint` buttons). Its properties are the rows, `show-finder-note` (set to
  `cfg!(target_os = "macos")` from Rust) and the callbacks `open(int)`, `remove(int)`,
  `open-repository()` and `close()`. `dialogs.slint` exports it as it exports the other windows.
- **`integrations/macos/Host/main.swift`.** `applicationDidFinishLaunching` calls a new
  `openWelcome()` instead of `showHelp()` when no request was handled. The header comment says
  what a normal launch now does.
- No change to the Finder extension, the Nautilus extension, the Explorer extension or
  `Info.plist`.

## Docs

- `docs/divergences.md`:
  - "Additional dialogs" gains a row **Landing page**. TortoiseGit: none. KoopaGit: `/command:welcome`
    lists the recently opened repositories (recorded by every command that opens on a
    repository, at most 20, in `History\RecentRepositories`), opens one's Log with one click, and
    has "Open repository...". Reason: added at the user's request (#178), so that opening
    KoopaGit as an app shows a window.
  - "Shell integration" gains a row **App launchers**: the KoopaGit Start Menu shortcut, the
    Linux desktop entry and opening `KoopaGit.app` normally all open the landing page, and the
    Finder extension hint moved from the host's alert into the landing page on macOS. Reason:
    #178.
  - The "Installer" row names the new **KoopaGit** shortcut beside **Settings** and
    **About KoopaGit**.
  - The "Subcommand syntax" row: no arguments outside a repository opens the landing page when
    no terminal is attached, and prints usage otherwise.
- `README.md`, "Using KoopaGit": one paragraph saying that opening KoopaGit from Applications,
  the Start menu or the app launcher shows recent repositories, and add
  `koopagit welcome   # recent repositories` to the example block.
- `integrations/macos/README.md`: the host's line in the file table says that opening the app
  shows the landing page.

## Tests

- `crates/koopagit-core/src/recent.rs`:
  - `record` puts a new path first, moves an existing path to the front without a second copy,
    and keeps at most 20 entries (record 21, the oldest is gone).
  - `record` returns false and changes nothing when the path is already first.
  - On Unix, `record` of a path that is not valid UTF-8 returns false and stores nothing.
  - `list` skips empty values and repeated paths (set the keys directly).
  - `remove` takes out one path and keeps the order of the rest. It returns false for a path
    that is not listed.
  - `prune` with a closure drops exactly the paths it rejects, and returns false when it rejects
    none.
- `crates/koopagit-core/src/settings.rs`: `set_history` replaces a longer list with a shorter
  one, leaving no stale `<name>N` keys. The existing `push_history` tests still pass.
- `crates/koopagit-proc/src/main.rs`:
  - `effective_args`: empty list in a repository gives `["log"]` and never calls `on_terminal`
    (the closure panics); empty list outside a repository without a terminal gives
    `["welcome"]`; with a terminal it gives an empty list; a non-empty list calls neither
    closure. The #176 tests are updated to the new signature.
  - `lookup("welcome")` is `Lookup::Run("welcome", Needs::Nothing)`.
  - `records_recent` is true for `WorkingTree` and `WorkingTreeOrBare` and false for `Nothing`.
- `crates/koopagit-proc/src/cli.rs`: `parse(["welcome"])` gives the command `welcome`, and the
  long help contains the new `after_help` sentence.
- `crates/koopagit-dialogs/src/welcome.rs`: `row` gives `("repo", "/home/a/repo")` for
  `/home/a/repo`, and the full path twice for `/`.
- Shell and PowerShell changes pass CI's `shellcheck` and `PSScriptAnalyzer` steps.
  `scripts/package-release.sh linux-x86_64` is not run locally; CI's package job checks the
  new file in the archive.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass on the
workspace.

## To-dos

None.

## Decisions

### Decision 1: How does a launch from Applications, the Start menu or an app launcher reach the landing page?

- **A new launcher command, `welcome`, that each entry point passes.** The macOS host starts
  `koopagit-proc /command:welcome` on a normal launch, the Start Menu shortcut and the desktop
  entry pass it too.
- **Each entry point runs `koopagit` with no arguments.** The landing page then depends on the
  current folder and on how the launcher detects a GUI start.
- **Make the macOS host a full app that shows the page itself.** The host would need its own
  window code in Swift.

**Recommended:** a new launcher command, `welcome`, that each entry point passes.
**Chosen:** a new launcher command, `welcome`, that each entry point passes.
**Why:** an explicit command behaves the same on every platform and from any current folder. It
keeps the host thin, as the architecture rules ask, and uses the same pattern as the existing
Settings and About shortcuts. The Finder Sync host keeps all of its request handling.

### Decision 2: What does `koopagit` with no arguments do outside a repository?

- **Landing page when no terminal is attached, usage text otherwise.** A terminal user sees what
  #176 settled. A GUI launcher that runs the bare command gets a window.
- **Always the landing page.** Reopens #176, Decision 1, which settled the usage text for the
  terminal.
- **Always the usage text, as today.** A launcher that runs the bare command shows nothing.

**Recommended:** landing page when no terminal is attached, usage text otherwise.
**Chosen:** landing page when no terminal is attached, usage text otherwise.
**Why:** the issue asks for the landing page when the bare command runs from a GUI launcher, and
#176 settled the usage text for a person at a terminal. Checking whether stderr is a terminal
serves both. On Windows a console program always gets a console, so there the bare command keeps
printing usage. The Start Menu shortcut passes `welcome`, so this does not matter there.

### Decision 3: Is the landing page its own window or the Log window's empty tab?

- **Its own window.** A new `welcome` command and window.
- **The Log window's empty tab state.** Needs #177's tabs.

**Recommended:** its own window.
**Chosen:** its own window.
**Why:** #177 has not landed, so the Log has no tab to be empty. A separate window can become the
new-tab state later without changing the stored list.

### Decision 4: Which launches record a repository?

- **Every command that needs a repository and finds one.** Recorded once, in the launcher.
- **Only the Log.** Recorded in the Log dialog.

**Recommended:** every command that needs a repository and finds one.
**Chosen:** every command that needs a repository and finds one.
**Why:** the issue asks for "each time a dialog opens on it (at least Log)". A person who only
commits from the file manager still works in that repository. One place in the launcher covers
every dialog, and nothing is written when the repository is already first.

### Decision 5: Where is the list stored, and how long is it?

- **A history list in `settings.ini`, `History\RecentRepositories\pathN`, at most 20.**
  Uses the existing history format and the settings file's lock.
- **A separate file next to `settings.ini`.** Needs its own format and locking.
- **Use `MaxHistoryItems` (default 25) as the limit.** That setting is for combo box history.

**Recommended:** a history list in `settings.ini`, at most 20.
**Chosen:** a history list in `settings.ini`, at most 20.
**Why:** the issue asks for KoopaGit's config, and `settings.ini` already holds every history
list with safe concurrent saves. A fixed 20 fits the page without a long scroll and keeps the
combo box setting for combo boxes.

### Decision 6: What happens to the landing page after it opens a repository?

- **It closes.** The Log replaces it.
- **It stays open.** A person can open several repositories from it.

**Recommended:** it closes.
**Chosen:** it closes.
**Why:** the page's job is to get to a repository. Opening KoopaGit again shows it again, and
an open page that is left behind is one more window to close.

### Decision 7: When are entries for missing folders dropped?

- **When the landing page opens, and on a click on a missing entry.** The list on screen never
  shows a folder that is gone.
- **Only when recording.** Missing folders would stay visible until the next record.

**Recommended:** when the landing page opens, and on a click on a missing entry.
**Chosen:** when the landing page opens, and on a click on a missing entry.
**Why:** the issue asks that entries whose folder no longer exists are dropped. Checking at
open time covers what the person sees. The check on click covers a folder removed while the
page is open.

### Decision 8: What happens to the macOS host's help alert?

- **Its text moves into the landing page as a note shown only on macOS.** The alert goes.
- **Show the alert first, then the landing page.** Two windows on every launch.
- **Drop the text.** The installer already points at System Settings.

**Recommended:** move its text into the landing page as a macOS-only note.
**Chosen:** move its text into the landing page as a macOS-only note.
**Why:** a normal launch of the app was the only place that explained the Finder extension and
the watched folders. The note keeps that help where the person now lands, without a second
window.

### Decision 9: What is the command called?

- **`welcome`.** `koopagit welcome`, `/command:welcome`.
- **`start`.** Close to the upstream `firststart` command, which is the first-start wizard.
- **`recent`.** Names only the list, not the "Open repository..." button.

**Recommended:** `welcome`.
**Chosen:** `welcome`.
**Why:** it names the page a person sees when opening the app. It is not confused with
`firststart`, and it still fits if the page gains more than the list.
