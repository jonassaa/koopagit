# Changelog

All notable changes to KoopaGit are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.0] - 2026-12-17

### Added

- **Collapse unchanged lines** in Settings › Diff, merge and blame › Diff
  viewer (`TortoiseGitMerge\Collapsed`, on by default). Turned off, the diff
  pane in the Log, Compare Revisions and KoopaGitMerge shows each file whole
  instead of folding its unchanged lines. Each newly opened file starts as
  the setting says, and ≡ still switches the file on screen.

### Changed

- The Settings dialog has a new layout. A sidebar lists eleven categories by
  purpose, such as Log, Commit and File manager, and the selected category
  shows its sections as cards. Every setting has a short explanation under
  it. A search field (Ctrl+F, or Cmd+F on macOS) finds any setting by its
  name, explanation or settings key, and opens it. The two context menu
  pages are one table with a **Top level** and an **Only with Shift**
  column, beside a preview of the right-click menu. Options KoopaGit does
  not use are no longer shown; the search still lists them as not
  available.

## [0.4.0] - 2026-12-16

### Changed

- The landing page has a side column with the KoopaGit logo, version and the
  **Open repository...**, **Settings** and **Close** buttons. Each recent
  repository shows its folder name, current branch, when it was last opened
  and its full path, and a first launch shows an invitation to open a
  repository.

### Fixed

- `install.ps1 -PauseAtEnd` waits for Enter once when it downloads a release,
  not twice.
- An uninstall run with `irm | iex` that needs administrator rights and finds
  no installer file stops before it removes anything, and says how to
  uninstall instead.

## [0.3.0] - 2026-12-15

### Added

- The Log window has tabs, one repository per tab. `×` closes a tab and `+`
  opens another repository. Running `koopagit log` or Show Log while a Log
  window is open adds a tab to that window, or selects the matching one,
  instead of opening a second window. Each tab keeps its filter text and
  selected commit, and the next Log window reopens the tabs open when the
  last one closed.
- The Log window has **Fetch...**, **Pull...** and **Push...** buttons in the
  Jump row. Each opens its dialog for the Log's repository, and the Log
  reloads when that dialog closes.
- `koopagit` without arguments, inside a git repository, opens that
  repository's Log, as `koopagit log` does.
- Opening KoopaGit from Applications on macOS, the Start menu on Windows or
  the app launcher on Linux opens a landing page. It lists the repositories
  opened in KoopaGit, most recent first, and a click opens one's Log.
  **Remove** takes an entry off the list, and **Open repository...** picks a
  folder. `koopagit welcome` opens the page from a terminal.
- The installers add a **KoopaGit** Start Menu shortcut on Windows and a
  `koopagit.desktop` entry on Linux.

### Changed

- The landing page has a new look. A side column holds the logo, the version
  and the buttons, including a new **Settings** button. Each entry shows the
  repository's branch and when it was last opened, and the arrow keys, Enter
  and Delete work in the list. A first launch shows how to open a repository.

### Removed

- The prebuilt release for macOS on Intel (`macos-x86_64`). On an Intel Mac,
  the installer and `koopagit update` build KoopaGit from source. The
  releases already published keep their Intel archives.

## [0.2.0] - 2026-12-14

### Changed

- A dialog command typed in a terminal returns to the prompt at once, and
  closing the terminal leaves the dialog open. `--wait` (`/wait`) waits until
  the dialog closes, as before.
- `koopagit update` installs the latest release, whichever way KoopaGit was
  installed. `koopagit update --from-source` builds the latest `main` from
  source, as `koopagit update` did for a build from source before.

### Fixed

- In the diff and patch panes, changed-character highlights, the caret, the
  selection and click positions line up with the text instead of drifting
  right along a long line.

## [0.1.0] - 2026-12-11

The first release of KoopaGit, with prebuilt archives for Windows x64, macOS
(Apple silicon and Intel) and Linux x86_64 (glibc 2.35 or newer). Each archive
is listed in `SHA256SUMS`.

### Added

- Prebuilt releases. `install.sh` and `install.ps1` download and install the
  latest release when one fits the machine, and build from source otherwise
  or with `--from-source` / `-FromSource`. On Windows a prebuilt install is
  listed in Add/Remove Programs and the Start Menu.
- `koopagit update` on a prebuilt installation runs the installer with
  `--update` / `-Update`, so it updates to the latest release.
- Explorer, Finder and Nautilus show the new overlays when a KoopaGit command
  that changes the working tree ends.
- `koopagit-shell status --stdin` reads the path list from standard input,
  separated by NUL when the input contains one, else by newlines, so callers
  are not limited by the command-line length. `koopagit-shell --help` prints
  the usage.
- `koopagit-shell menu --stdin` reads the selected paths from standard input
  with the same separator rule, so a selection of any size gets a context menu.

### Changed

- Faster overlays and context menus: one overlay query runs one status per
  repository instead of one per path, and large untracked or ignored folders
  are no longer listed file by file. The context menu takes a folder's status
  from the index instead of a full recursive status, so a folder with only
  added files gets the same entries as any versioned folder.
- The First Start Wizard welcomes you to KoopaGit as "a Git client inspired by
  TortoiseGit" and no longer calls it a clone.

### Fixed

- Nautilus loads emblems in the background, one helper run per folder, so a
  slow status no longer freezes the window. Its status cache is bounded, and a
  failed or timed-out status is not retried for 30 seconds. Folders and
  selections of any size get emblems and menus.
- Finder stops a hung helper after a deadline (5 seconds for the menu, 10 for
  status), keeps a bounded status cache, sends folders and selections of any
  size on standard input, and clears a badge whose file no longer has one.

[Unreleased]: https://github.com/jonassaa/koopagit/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/jonassaa/koopagit/releases/tag/v0.5.0
[0.4.0]: https://github.com/jonassaa/koopagit/releases/tag/v0.4.0
[0.3.0]: https://github.com/jonassaa/koopagit/releases/tag/v0.3.0
[0.2.0]: https://github.com/jonassaa/koopagit/releases/tag/v0.2.0
[0.1.0]: https://github.com/jonassaa/koopagit/releases/tag/v0.1.0
