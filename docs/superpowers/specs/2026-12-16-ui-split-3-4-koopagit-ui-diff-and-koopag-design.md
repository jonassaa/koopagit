# UI split 3/4: the `koopagit-ui-diff` and `koopagit-ui-remote` crates

Issue: #194

## Goal

Two more crates come out of `koopagit-ui`, as section 6 of `docs/ui-crates.md` recommends:

- `koopagit-ui-diff` compiles `filediff.slint` and `viewers.slint`: the File Diff dialog, and
  the Diff, Conflict, Unified Diff and Blame viewers.
- `koopagit-ui-remote` compiles `sync.slint`, `push.slint`, `pullfetch.slint` and
  `clone.slint`: the Sync, Push, Pull/Fetch and Clone dialogs.

Both follow `koopagit-ui-log`, and they are built the same way as the four dialog crates of parts
1 and 2 (#192 and #193, specs
`docs/superpowers/specs/2026-12-16-ui-split-1-4-koopagit-ui-commit-and-koop-design.md` and
`docs/superpowers/specs/2026-12-16-ui-split-2-4-koopagit-ui-refbrowse-and-k-design.md`).
`koopagit-dialogs` depends on both and re-exports both. Every dialog looks and works as before,
and users see no change.

The build measures each UI crate's generated size and peak memory, and records them in
`docs/ui-crates.md`.

This is part 3 of 4. Parts 1 and 2 are merged. Part 4 moves the last group of section 6
(`koopagit-ui-extras`) and touches the same files.

## Changes

### New crate `crates/koopagit-ui-diff`

- `Cargo.toml`: a copy of `koopagit-ui-files`'s, with the name `koopagit-ui-diff` and a
  `description` that names the File Diff dialog and the Diff, Conflict, Unified Diff and Blame
  viewers. It has:
  - no `links` key;
  - `[lib]` with `test = false`, `doctest = false` and `bench = false`, and the same comment;
  - the feature `debug-info = ["koopagit-ui-common/debug-info"]`, and the same comment;
  - the dependencies `koopagit-ui-common.workspace = true` and `slint = "1.18"`;
  - the build dependency `slint-build = { version = "1.18", features = ["experimental-module-builds"] }`.
- `build.rs`: a copy of `koopagit-ui-files`'s. It compiles `ui/dialogs.slint` with the same
  style choice (`cupertino` on macOS, `fluent` elsewhere) and the same `debug-info` handling.
- `src/lib.rs`: `slint::include_modules!();`, with a doc comment that names the dialogs and the
  two `.slint` files, says that the shared globals and structs come from `koopagit-ui-common`,
  and says that `koopagit-dialogs` re-exports everything here.
- `ui/filediff.slint` and `ui/viewers.slint`: moved from `crates/koopagit-ui/ui/` with
  `git mv`, with no change to their content. Their imports keep working:
  - `filediff.slint` imports `KeyMenu` from `"../../koopagit-ui-common/ui/remote_widgets.slint"`
    (section 1 of `docs/ui-crates.md`, "Adjustments"). The new crate sits beside `koopagit-ui`
    under `crates/`, so the path is the same.
  - The other imports are from `"std-widgets.slint"` and `"@koopagit_ui_common"`. Neither file
    imports a file that stays in `koopagit-ui`, and no file that stays imports either of them.
- `ui/dialogs.slint` (new): the crate's root file. It has the same header comment as the root
  files of the other dialog crates, then the same `import { … } from "@koopagit_ui_common";` of
  all 9 shared globals and all 10 shared structs:
  `Theme, Colors, FileListBridge, ViewerStyle, ViewerKeys, SyntaxColors, DiffPane, PatchPane, KeyboardPrefs,`
  `FileRow, FileColumn, MenuLeaf, MenuSub, MenuBlock, DiffRow, TextSpan, Seg, RulerMark, UDiffLine`.
  It then has the two export lines that leave `koopagit-ui`'s root file, unchanged:
  - `export { DiffViewer, ConflictRow, ConflictViewer, UDiffViewer, BlameRow, BlameViewer } from "viewers.slint";`
  - `export { FileDiffDialog } from "filediff.slint";`

### New crate `crates/koopagit-ui-remote`

The same as `koopagit-ui-diff`, with these differences:

- The name is `koopagit-ui-remote`. The `description` and the doc comment in `src/lib.rs` name
  the Sync, Push, Pull/Fetch and Clone dialogs and the four `.slint` files.
- `ui/sync.slint`, `ui/push.slint`, `ui/pullfetch.slint` and `ui/clone.slint` move here with
  `git mv`, with no change to their content. `sync.slint` imports `KeyMenu` by the same relative
  path as `filediff.slint`. The other imports are from `"std-widgets.slint"` and
  `"@koopagit_ui_common"`.
- `ui/dialogs.slint` has the same header comment and the same import of the 9 globals and 10
  structs. Its exports are the four lines that leave `koopagit-ui`'s root file, unchanged and in
  the order they have there:
  - `export { PushDialog } from "push.slint";`
  - `export { PullFetchDialog } from "pullfetch.slint";`
  - `export { SyncDialog, SyncCommit } from "sync.slint";`
  - `export { CloneDialog } from "clone.slint";`

### `crates/koopagit-ui`

- `ui/dialogs.slint`: the six export lines named above go. The import of the shared globals
  and structs stays as it is. Every other export stays, in its order.
- `Cargo.toml`: the `description` also says that the diff and blame dialogs and viewers live in
  `koopagit-ui-diff` and the sync, push, pull, fetch and clone dialogs in `koopagit-ui-remote`.

### `crates/koopagit-dialogs`

- `Cargo.toml`: the dependencies `koopagit-ui-diff.workspace = true` and
  `koopagit-ui-remote.workspace = true`, after the other UI crates. The dev-dependencies
  `koopagit-ui-diff = { workspace = true, features = ["debug-info"] }` and
  `koopagit-ui-remote = { workspace = true, features = ["debug-info"] }`, after the others.
- `src/lib.rs`: `pub use koopagit_ui_diff::*;` and `pub use koopagit_ui_remote::*;`, beside
  the other seven, in alphabetical order as now. The rest of the crate keeps reaching the types
  as `crate::X`. No other source file changes, unless the compiler shows that one must.

### Workspace

- `Cargo.toml`: `koopagit-ui-diff` and `koopagit-ui-remote` join `[workspace.dependencies]`.
  Each gets `[profile.dev.package.<name>] debug = false`, after the other seven entries. The
  workspace members are `crates/*`, so they need no change.
- `Cargo.lock`: updated by cargo for the two new crates and committed, so that the `--locked`
  commands pass. No new external package.

### `docs/architecture.md`

The crate list gains one line for each new crate, in the style of the lines for the other dialog
crates. The line for `koopagit-ui` stays as it is.

### `docs/ui-crates.md`

- **The opening table and paragraph** list the nine UI crates. The paragraph says that
  `koopagit-dialogs` depends on and re-exports all nine, and that every dialog crate depends
  only on `koopagit-ui-common`, so cargo can compile all eight in parallel.
- **Section 1** names the new root files in the root file rule: `dialogs.slint` in
  `koopagit-ui` and the six dialog crates of parts 1 to 3, and `log.slint` in `koopagit-ui-log`.
  "Adjustments" says that `filediff.slint` is now in `koopagit-ui-diff` and `sync.slint` in
  `koopagit-ui-remote`, and that their `KeyMenu` import path is unchanged. No user of `KeyMenu`
  is left in `koopagit-ui`.
- **Section 2**: the `cargo clean -p` command names all nine UI crates. A sentence says how to
  measure `cupertino` on a machine that is not macOS (see "How the build measures").
- **Section 3** keeps its three tables and their text as they are. It gets a new table, "After
  the diff and remote split (#194)", with one row for each of the nine UI crates and one row for
  the largest `koopagit-dialogs` compile. The columns are the same as the other tables'. When
  the build runs on another machine than the Apple M4 Pro of the earlier tables, the table also
  has a first row, "Base: `koopagit-ui` before this split", as the first table has (see "How
  the build measures"). The text above the table states the date, the commit, the machine, the
  OS, rustc, the style (`cupertino`) and the job count (`-j3`). The whole `cargo test --no-run`
  and `cargo clippy` times are stated. A few bullets say what the numbers show, at least:
  - whether each new crate stayed near 2 GB and near 8 MB of generated code;
  - what `koopagit-ui`'s generated size and test build peak are now, and how they compare with
    the base;
  - when the machine differs from the earlier tables', that memory and time are compared only
    within this table, and that the generated sizes can be compared with every table.
- **Section 4** gets rows for the two new crates and new numbers for `koopagit-ui`, with
  `cupertino` and `fluent`, measured as before (see "How the build measures"). The sentence
  under the table states the date and this split (#194), and the `koopagit-ui` sizes before it.
- **Section 5** covers all nine UI crates. Each claim is checked again as the Verification
  section below says. The last claim names the generated `dialogs.rs` of the six dialog crates
  that #192, #193 and #194 added, and says which of them re-export `FileRow` and
  `FileListBridge`.
- **Section 6**: the rows of `koopagit-ui-diff` and `koopagit-ui-remote` are marked "(done)",
  as the other finished rows are. Their measured peak stays the number from the
  recommendation's method. The first bullet also gives the numbers under cargo for the two new
  crates, and says on which machine they were measured when it is not the Mac of the earlier
  numbers.

### Left alone

- `.github/workflows/*`, `breeze.yml`, `CONTRIBUTING.md` and `CLAUDE.md`. The commands stay
  `--workspace --all-targets`, and new crates join the workspace on their own.
- The content of the six moved `.slint` files.
- The header comment that every dialog crate's root file copies from `koopagit-ui`'s. Part 4
  copies it again.
- `CHANGELOG.md`: users see no change.
- `docs/divergences.md`: the split is internal, so it is not a difference from TortoiseGit.
- The specs and plans under `docs/superpowers/` and `docs/plans/` that name the old paths of the
  moved files. They are history.
- `scripts/rustc-peak-rss.sh`: it already measures on macOS and on Linux.
- The last group of section 6 (`koopagit-ui-extras`). Part 4 moves it.
- The Slint version: `1.18` in the manifests and `1.18.1` in `Cargo.lock`.

## How the build measures

As section 2 of `docs/ui-crates.md` says, with `cupertino` and `-j3`, on the machine the build
runs on:

1. **The style.** On macOS, every UI crate already uses `cupertino`. On any other OS, the
   `build.rs` of every UI crate (all nine) is set to `cupertino` for steps 2 to 5, and the change
   is not committed. `scripts/rustc-peak-rss.sh` needs `/usr/bin/time`; without it the log stays
   empty, and the build installs GNU time or reports that it cannot measure.
2. `cargo clean`, then
   `RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/test.log cargo test --workspace --locked --no-run -j3`.
3. `cargo clean -p` for each of the nine UI crates, then the same wrapper with
   `cargo clippy --workspace --all-targets --locked -j3 -- -D warnings`, logging to
   `/tmp/clippy.log`.
4. The generated size of each UI crate: the size of its `.rs` file in its `OUT_DIR`, with
   `debug-info`.
5. **The base, on another machine only.** When the machine is not the Apple M4 Pro of the earlier
   tables, steps 2 and 3 also run on the base commit (`b29eecf`, main before this split), in a
   separate worktree and target directory, with `cupertino` set the same way. The table's base
   row takes `koopagit-ui`'s lines from those logs.
6. For section 4: one build without `debug-info` with `cupertino` and one with every UI crate's
   `build.rs` set to `fluent`. Neither change is committed.

The aim of about 8 MB of `cupertino` generated code and about 2 GB of peak memory per new crate
is an expectation, not a gate. Section 6 measured the groups at 7.8 MB (diff) and 8.4 MB
(remote). If a crate needs more, `docs/ui-crates.md` says how much, and section 6 says what that
means for part 4. The build does not regroup the files.

## Verification

- The contract's `verify` command passes:
  `cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked`.
  This includes the Slint UI tests in `koopagit-dialogs/tests` that query elements with
  `debug-info`, among them `keyboard_viewers`, `keyboard_remote`, `diffpane`, `compare_live`
  and `compare_reload`, which open the moved dialogs.
- **One type per shared struct and global.** In the generated `dialogs.rs` of
  `koopagit-ui-diff` and `koopagit-ui-remote`, `FileRow`, `MenuBlock`, `Theme`,
  `FileListBridge` and `KeyboardPrefs` appear only as paths into `koopagit_ui_common`, where
  they appear at all. Neither file defines them.
- **`debug = false` holds.** In `cargo build --workspace -v`, the compile lines of
  `koopagit_ui_diff` and `koopagit_ui_remote` have no `-C debuginfo` flag.
- **`debug-info` reaches every UI crate in tests.** In `cargo test --workspace --no-run -v`, the
  compile lines of all nine UI crates have `--cfg 'feature="debug-info"'`.
- **No test harness for the UI crates.** `cargo test --workspace --no-run -v` compiles none of
  the nine UI crates with `--test`. `cargo clippy --workspace --all-targets -v` checks each of
  them once.
- **The dialogs look and work as before.** With
  `cargo run -p koopagit-proc -- /command:<name> /path:.`, the commands `diff`, `blame`,
  `sync`, `push`, `pull`, `fetch` and `clone`, and `showcompare` with two revisions of this
  repository, open their dialogs with the theme and layout of the base commit. The build skips
  this check when the machine cannot show a window, and says so.
- `docs/ui-crates.md` has the new table in section 3 and the changes to sections 1, 2, 4, 5 and
  6, with measured numbers and no gaps.

## To-dos

None.

## Decisions

### Decision 1: What is each new crate's root file?

- **A new `ui/dialogs.slint` in each crate.** It imports the shared globals and structs and
  exports the crate's dialogs, as the root files of the other dialog crates do.
- **One of the dialog files is the root**, as `log.slint` is in `koopagit-ui-log`. For example,
  `viewers.slint` imports the library's names and re-exports `FileDiffDialog`.

**Recommended:** a new `ui/dialogs.slint` in each crate.
**Chosen:** a new `ui/dialogs.slint` in each crate.
**Why:** parts 1 and 2 settled this shape for crates of several dialog files. The same root file
name and build script in every dialog crate keep the root file rule in one obvious place, and
the dialog files move unchanged.

### Decision 2: Which shared names does each new root file import?

- **All 9 globals and 10 structs the library exports**, the same list as the other root files.
- **Only the names the crate's dialogs use.**

**Recommended:** all 9 globals and 10 structs.
**Chosen:** all 9 globals and 10 structs.
**Why:** the issue asks for every shared global and struct. A missing name gives the crate its
own copy of a type, and Slint reports no error: the mismatch shows up only in
`koopagit-dialogs`. `viewers.slint` alone uses `DiffRow`, `TextSpan`, `Seg`, `RulerMark`,
`UDiffLine`, `ViewerStyle` and `ViewerKeys`, so a short list would be easy to get wrong.

### Decision 3: How are the numbers measured when the build does not run on the Mac of the earlier tables?

- **Force `cupertino` and add a base row.** Every UI crate's `build.rs` is set to `cupertino`
  for the measurement only. The base commit is measured on the same machine, and the new table
  gets a base row for `koopagit-ui`, so the before and after peaks come from one machine.
- **Force `cupertino`, with no base row.** The new table is compared with the earlier tables'
  peaks, although the machine, OS and rustc differ.
- **Measure with the machine's own style** (`fluent` on Linux and Windows).

**Recommended:** force `cupertino` and add a base row.
**Chosen:** force `cupertino` and add a base row.
**Why:** this item's build may run on Linux, and the earlier tables come from macOS with an
older rustc. Peak memory depends on the OS and the compiler, so a comparison across machines
would mislead. The generated code does not depend on the machine, so forcing `cupertino` keeps
the sizes comparable with every table and with the 8 MB aim. One more pair of builds on the base
costs a few minutes. On the Mac, the earlier tables already are the base, and no base row is
added, as in part 2.

### Decision 4: How does section 3 of `docs/ui-crates.md` take the new numbers?

- **A new table for this split, below the other three.** Their numbers and text stay as they
  are.
- **Replace the table of part 2.** One fewer table, but the numbers that part 2's bullets
  discuss are gone.

**Recommended:** a new table for this split.
**Chosen:** a new table for this split.
**Why:** parts 1 and 2 chose one table per part. Each table is one run on one commit, so its
numbers can be compared with each other, and the reader can see `koopagit-ui`'s peak go down
from part to part.

### Decision 5: Does section 4 (style) get new numbers?

- **Yes.** The build also measures the two new crates and the smaller `koopagit-ui` with
  `cupertino` and `fluent`, without `debug-info`.
- **No.** The issue names only sections 3 and 6.

**Recommended:** yes.
**Chosen:** yes.
**Why:** without new numbers, section 4's row for `koopagit-ui` describes a crate that no
longer exists in that form, and it would mislead part 4. The two extra builds take a few
minutes, and the sizes do not depend on the machine.

### Decision 6: What happens if a new crate is larger than the aim?

- **Record it and keep the groups.** `docs/ui-crates.md` states the numbers, and section 6 says
  what they mean for part 4.
- **Regroup the files in this item.** For example, move `clone.slint` to another crate if
  `koopagit-ui-remote` is over 8 MB.

**Recommended:** record it and keep the groups.
**Chosen:** record it and keep the groups.
**Why:** the issue fixes the two groups. Section 6 measured `koopagit-ui-remote` at 8.4 MB and
1.7 GB, a little over the size aim but under the memory aim, and `koopagit-ui-refs` already
ships at 8.3 MB. A regroup would change what part 4 creates, and that is a decision for a person,
not for the build.
