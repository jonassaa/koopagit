# Architecture

```
crates/koopagit-core       git/domain library (no GUI/OS deps): gix status/log, git CLI,
                           TortoiseGitProc argument grammar, git command lines, settings store
crates/koopagit-shell      platform-independent shell logic: ITEMIS flags, menu table,
                           overlays, path filters; plus the `koopagit-shell` helper binary
crates/koopagit-dialogs    Slint dialogs (modelled on TortoiseProc's)
crates/koopagit-ui         the Settings, Bugtraq Regex Tester, Revision Graph, Welcome, Ask Pass, Progress, Message Box and Apply Patch dialogs' Slint markup
crates/koopagit-ui-common  the shared Slint files: theme, widgets, globals, structs (docs/ui-crates.md)
crates/koopagit-ui-log     the Log, Statistics and Notes dialogs' Slint markup
crates/koopagit-ui-commit  the Commit and Rebase dialogs' Slint markup
crates/koopagit-ui-refs    the Switch, Branch/Tag, Merge, Abort Merge, Stash, Reset and Worktree dialogs' Slint markup
crates/koopagit-ui-refbrowse  the RefLog, Browse References, Delete Remote Tag, Submodule Update, Add and Diff and Request Pull dialogs' Slint markup
crates/koopagit-ui-files   the File List, LFS Locks, Clean, Ignore, Working Tree, Create Repository and Input dialogs' and the list progress window's Slint markup
crates/koopagit-ui-diff    the File Diff dialog's and the Diff, Conflict, Unified Diff and Blame viewers' Slint markup
crates/koopagit-ui-remote  the Sync, Push, Pull/Fetch and Clone dialogs' Slint markup
crates/koopagit-ui-extras  the Export, Format Patch, Repository Browser, SVN, Send Mail, Commit Is On Refs, First Start and About dialogs' Slint markup
crates/koopagit-proc       the launcher: `koopagit-proc /command:<name> /path:<p>`,
                           or `koopagit <command> [options] [path...]`
crates/koopagit-explorer   Windows Explorer COM extension (empty elsewhere)
integrations/nautilus      nautilus-python extension + emblems (Linux)
integrations/macos         Finder Sync extension + host app (macOS)
docs/spec                  behaviour specs extracted from upstream TortoiseGit
```

## Flow

1. A file manager asks for a menu or a status:
   - Windows: the in-process DLL calls `koopagit-shell` logic directly.
   - macOS/Linux: the extension runs `koopagit-shell menu ...` (JSON) or
     `koopagit-shell status ...` (NUL-terminated `overlay<TAB>path` records).
2. Clicking a menu item runs its `invoke` array (`koopagit-shell invoke ...`),
   which starts `koopagit-proc` detached with TortoiseGitProc-compatible
   arguments (multiple paths via `/pathfile:`) and `/wait`.
3. `koopagit-proc` finds the repository, loads settings and opens the dialog.
   Mutating git operations shell out to `git` with TortoiseGit's arguments.

Extensions never run git operations or dialogs themselves, so a crash or hang
in a dialog cannot take the file manager down.
