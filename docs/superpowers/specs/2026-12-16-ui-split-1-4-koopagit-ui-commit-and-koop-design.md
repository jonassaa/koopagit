# UI split 1/4: the `koopagit-ui-commit` and `koopagit-ui-refs` crates

Issue: #192

## Goal

Two more crates come out of `koopagit-ui`, as section 6 of `docs/ui-crates.md` recommends:

- `koopagit-ui-commit` compiles `commit.slint` and `rebase.slint`: the Commit dialog and the
  Rebase dialog.
- `koopagit-ui-refs` compiles `refs.slint`, `reset.slint` and `worktree.slint`: the Switch,
  Branch/Tag, Merge, Abort Merge, Stash, Reset, New Worktree and Worktree List dialogs.

Both follow `koopagit-ui-log`. `koopagit-dialogs` depends on both and re-exports both. Every
dialog looks and works as before, and users see no change.

The build measures each UI crate's generated size and peak memory, and records them in
`docs/ui-crates.md`.

This is part 1 of 4. Parts 2 to 4 move the other groups of section 6 and touch the same files.
They wait for this item.

## Changes

### New crate `crates/koopagit-ui-commit`

- `Cargo.toml`: a copy of `koopagit-ui-log`'s, with the name `koopagit-ui-commit` and a
  `description` that names the Commit and Rebase dialogs. It has:
  - no `links` key;
  - `[lib]` with `test = false`, `doctest = false` and `bench = false`, and the same comment;
  - the feature `debug-info = ["koopagit-ui-common/debug-info"]`, and the same comment;
  - the dependencies `koopagit-ui-common.workspace = true` and `slint = "1.18"`;
  - the build dependency `slint-build = { version = "1.18", features = ["experimental-module-builds"] }`.
- `build.rs`: a copy of `koopagit-ui`'s. It compiles `ui/dialogs.slint` with the same style
  choice (`cupertino` on macOS, `fluent` elsewhere) and the same `debug-info` handling.
- `src/lib.rs`: `slint::include_modules!();`, with a doc comment that says the crate holds the
  Commit and Rebase dialogs, that the shared globals and structs come from
  `koopagit-ui-common`, and that `koopagit-dialogs` re-exports everything here.
- `ui/commit.slint` and `ui/rebase.slint`: moved from `crates/koopagit-ui/ui/` with `git mv`,
  with no change to their content. Their relative imports keep working, because the new crate
  sits beside `koopagit-ui` under `crates/`:
  - `commit.slint` imports `../../koopagit-ui-common/ui/fonts/CascadiaCode-Regular.ttf`.
  - `rebase.slint` imports `KeyMenu` from `../../koopagit-ui-common/ui/remote_widgets.slint`
    (section 1 of `docs/ui-crates.md`, "Adjustments").
- `ui/dialogs.slint` (new): the crate's root file. It has the same header comment as
  `koopagit-ui`'s `dialogs.slint`, then the same `import { … } from "@koopagit_ui_common";`
  of all 9 shared globals and all 10 shared structs:
  `Theme, Colors, FileListBridge, ViewerStyle, ViewerKeys, SyntaxColors, DiffPane, PatchPane, KeyboardPrefs,`
  `FileRow, FileColumn, MenuLeaf, MenuSub, MenuBlock, DiffRow, TextSpan, Seg, RulerMark, UDiffLine`.
  It then has the two export lines that leave `koopagit-ui`'s root file:
  - `export { CommitDialog } from "commit.slint";`
  - `export { RebaseDialog, RebaseRow } from "rebase.slint";`

### New crate `crates/koopagit-ui-refs`

The same as `koopagit-ui-commit`, with these differences:

- The name is `koopagit-ui-refs`. The `description` and the doc comment in `src/lib.rs` name
  the Switch, Branch/Tag, Merge, Abort Merge, Stash, Reset and Worktree dialogs.
- `ui/refs.slint`, `ui/reset.slint` and `ui/worktree.slint` move here with `git mv`, with no
  change to their content. `refs.slint` keeps its own `TriCheck` component. It is not exported
  from the root file, as today.
- `ui/dialogs.slint` has the same header comment and the same import of the 9 globals and 10
  structs. Its exports are:
  - `export { SwitchDialog, BranchTagDialog, MergeDialog, AbortMergeDialog, StashDialog } from "refs.slint";`
  - `export { ResetDialog } from "reset.slint";`
  - `export { NewWorktreeDialog, WorktreeListDialog, WorktreeRowData } from "worktree.slint";`

### `crates/koopagit-ui`

- `ui/dialogs.slint`: the five export lines named above go. The import of the shared globals
  and structs stays as it is. Every other export stays.
- `Cargo.toml`: the `description` says that the Commit and Rebase dialogs live in
  `koopagit-ui-commit` and the ref, reset and worktree dialogs in `koopagit-ui-refs`, beside
  the shared files and the Log dialog.

### `crates/koopagit-dialogs`

- `Cargo.toml`: the dependencies `koopagit-ui-commit.workspace = true` and
  `koopagit-ui-refs.workspace = true`, beside the other UI crates. The dev-dependencies
  `koopagit-ui-commit = { workspace = true, features = ["debug-info"] }` and
  `koopagit-ui-refs = { workspace = true, features = ["debug-info"] }`.
- `src/lib.rs`: `pub use koopagit_ui_commit::*;` and `pub use koopagit_ui_refs::*;`, beside
  the other three. The rest of the crate keeps reaching the types as `crate::X`. No other
  source file changes, unless the compiler shows that one must.

### Workspace

- `Cargo.toml`: `koopagit-ui-commit` and `koopagit-ui-refs` join `[workspace.dependencies]`.
  Each gets `[profile.dev.package.<name>] debug = false`, beside the other three entries. The
  workspace members are `crates/*`, so they need no change.
- `Cargo.lock`: updated by cargo for the two new crates and committed, so that the `--locked`
  commands pass. No new external package.

### `docs/architecture.md`

The crate list gains one line for each new crate. The line for `koopagit-ui` no longer says
"all but the Log dialog". It says that it holds the dialogs that are not yet in their own crate.

### `docs/ui-crates.md`

- **The opening table and paragraph** list the five UI crates. The paragraph says that
  `koopagit-dialogs` depends on and re-exports all five, and that the three dialog crates
  other than the Log crate depend only on `koopagit-ui-common`.
- **Section 1** names the new root files in the root file rule: `dialogs.slint` in
  `koopagit-ui`, `koopagit-ui-commit` and `koopagit-ui-refs`, and `log.slint` in
  `koopagit-ui-log`. "Adjustments" says that `rebase.slint` is now in `koopagit-ui-commit`,
  and that `commit.slint`'s font import is unchanged.
- **Section 2**: the `cargo clean -p` command names all five UI crates. The list of generated
  file names says that the dialog crates other than the Log crate generate `dialogs.rs`.
- **Section 3** keeps the base row and the measurements of the Log split, as they are. It gets
  a new table, "After the commit and refs split (#192)", with one row for each of the five UI
  crates and one row for the largest `koopagit-dialogs` compile. The columns are the same as
  the first table's. The text above the table states the date, the commit, the machine, the
  OS, rustc, the style (`cupertino`) and the job count (`-j3`). The whole `cargo test --no-run`
  and `cargo clippy` times are stated. A few bullets say what the numbers show, at least:
  whether each new crate stayed near 2 GB, and what `koopagit-ui`'s test build peak is now.
- **Section 4** gets rows for the two new crates and new numbers for `koopagit-ui`, with and
  without `fluent`, measured as before (see "How the build measures").
- **Section 5** covers all five UI crates. Each claim is checked again as the Verification
  section below says.
- **Section 6**: the rows of `koopagit-ui-commit` and `koopagit-ui-refs` are marked
  "(done)", as the Log row is. Their measured peak stays the number from the recommendation's
  method. The text says that section 3 has the numbers under cargo.

### Left alone

- `.github/workflows/*`, `breeze.yml`, `CONTRIBUTING.md` and `CLAUDE.md`. The commands stay
  `--workspace --all-targets`, and new crates join the workspace on their own.
- The content of the five moved `.slint` files.
- `CHANGELOG.md`: users see no change.
- `docs/divergences.md`: the split is internal, so it is not a difference from TortoiseGit.
- The other groups of section 6. Parts 2 to 4 move them.
- The Slint version: `1.18` in the manifests and `1.18.1` in `Cargo.lock`.

## How the build measures

As section 2 of `docs/ui-crates.md` says, on this macOS machine, with `cupertino` and `-j3`:

1. `cargo clean`, then
   `RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/test.log cargo test --workspace --locked --no-run -j3`.
2. `cargo clean -p` for each of the five UI crates, then the same wrapper with
   `cargo clippy --workspace --all-targets --locked -j3 -- -D warnings`, logging to
   `/tmp/clippy.log`.
3. The generated size of each UI crate: the size of its `.rs` file in its `OUT_DIR`, with
   `debug-info`.
4. For section 4: one build without `debug-info` with each crate's normal style, and one with
   each UI crate's `build.rs` set to `fluent`. The `fluent` change is not committed.

The aim of about 2 GB per new crate is an expectation, not a gate. If a crate needs more,
`docs/ui-crates.md` says how much, and section 6 says what that means for the later parts.

## Verification

- The contract's `verify` command passes:
  `cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked`.
  This includes the Slint UI tests in `koopagit-dialogs/tests` that query elements with
  `debug-info`.
- **One type per shared struct and global.** In the generated `dialogs.rs` of
  `koopagit-ui-commit` and `koopagit-ui-refs`, `FileRow`, `MenuBlock`, `Theme`,
  `FileListBridge` and `KeyboardPrefs` appear only as paths into `koopagit_ui_common`. Neither
  file defines them.
- **`debug = false` holds.** In `cargo build --workspace -v`, the compile lines of
  `koopagit_ui_commit` and `koopagit_ui_refs` have no `-C debuginfo` flag.
- **`debug-info` reaches every UI crate in tests.** In `cargo test --workspace --no-run -v`, the
  compile lines of all five UI crates have `--cfg 'feature="debug-info"'`.
- **No test harness for the UI crates.** `cargo test --workspace --no-run -v` compiles none of
  the five UI crates with `--test`. `cargo clippy --workspace --all-targets -v` checks each of
  them once.
- **The dialogs look and work as before.** With
  `cargo run -p koopagit-proc -- /command:<name> /path:.`, the commands `commit`, `rebase`,
  `switch`, `branch`, `merge`, `stashsave`, `reset`, `newworktree` and `worktreelist` open their dialogs with the
  theme and layout of the base commit. The build skips this check when the machine cannot show
  a window, and says so.
- `docs/ui-crates.md` has the new table in section 3 and the changes to sections 1, 2, 4, 5 and
  6, with measured numbers and no gaps.

## To-dos

None.

## Decisions

### Decision 1: What is each new crate's root file?

- **A new `ui/dialogs.slint` in each crate.** It imports the shared globals and structs and
  exports the crate's dialogs, as `koopagit-ui`'s root file does. The dialog files move
  unchanged, and `build.rs` is a copy of `koopagit-ui`'s.
- **One of the dialog files is the root**, as `log.slint` is in `koopagit-ui-log`. For example,
  `commit.slint` imports the library's names and re-exports `rebase.slint`'s dialog. One fewer
  file, but a dialog file then also does the crate's work, and the import list must be added
  to a file that does not use most of it.

**Recommended:** a new `ui/dialogs.slint` in each crate.
**Chosen:** a new `ui/dialogs.slint` in each crate.
**Why:** each new crate holds two or three dialog files, so a root file that only imports and
exports keeps the rule of section 1 in one obvious place. The same file name and build script
in every dialog crate make parts 2 to 4 a copy.

### Decision 2: Which shared names does each new root file import?

- **All 9 globals and 10 structs the library exports**, the same list as `koopagit-ui`'s root
  file.
- **Only the names the crate's dialogs use.**

**Recommended:** all 9 globals and 10 structs.
**Chosen:** all 9 globals and 10 structs.
**Why:** the issue asks for every shared global and struct. A missing name gives the crate its
own copy of a type, and Slint reports no error: the mismatch shows up only in
`koopagit-dialogs`. One full list costs nothing and cannot miss a name when a dialog starts to
use a new one.

### Decision 3: How does section 3 of `docs/ui-crates.md` take the new numbers?

- **A new table for this split, below the current one.** The base row and the Log split's
  numbers stay as they are. Parts 2 to 4 each add their own table.
- **Replace the current numbers.** One table always shows the current state, but the numbers
  the Log split's bullets discuss are gone.

**Recommended:** a new table for this split.
**Chosen:** a new table for this split.
**Why:** each table is one run on one commit, so its numbers can be compared with each other.
The Log split's bullets stay true for the numbers they discuss, and the reader can see how
`koopagit-ui`'s peak goes down from part to part.

### Decision 4: Does section 4 (style) get new numbers?

- **Yes.** The build also measures the two new crates and the smaller `koopagit-ui` with
  `cupertino` and `fluent`, without `debug-info`.
- **No.** The issue names only sections 3 and 6. Section 4's row for `koopagit-ui` then
  describes a crate that no longer exists in that form.

**Recommended:** yes.
**Chosen:** yes.
**Why:** a stale row would mislead parts 2 to 4, and the two extra builds take a few minutes.
