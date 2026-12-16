# UI split 2/4: the `koopagit-ui-refbrowse` and `koopagit-ui-files` crates

Issue: #193

## Goal

Two more crates come out of `koopagit-ui`, as section 6 of `docs/ui-crates.md` recommends:

- `koopagit-ui-refbrowse` compiles `refbrowse.slint`, `subupdate.slint`, `subadd.slint` and
  `subdiff.slint`: the RefLog, Browse References, Delete Remote Tag, Submodule Update,
  Submodule Add, Request Pull and Submodule Diff dialogs.
- `koopagit-ui-files` compiles `files.slint` and `listprogress.slint`: the File List, LFS
  Locks, Clean, Ignore, Working Tree, Create Repository and Input dialogs, and the list
  progress window.

Both follow `koopagit-ui-log`, and they are built the same way as `koopagit-ui-commit` and
`koopagit-ui-refs` in part 1 (#192, spec
`docs/superpowers/specs/2026-12-16-ui-split-1-4-koopagit-ui-commit-and-koop-design.md`).
`koopagit-dialogs` depends on both and re-exports both. Every dialog looks and works as before,
and users see no change.

The build measures each UI crate's generated size and peak memory, and records them in
`docs/ui-crates.md`.

This is part 2 of 4. Part 1 (#192) is merged. Parts 3 and 4 move the other groups of section 6
and touch the same files.

## Changes

### New crate `crates/koopagit-ui-refbrowse`

- `Cargo.toml`: a copy of `koopagit-ui-refs`'s, with the name `koopagit-ui-refbrowse` and a
  `description` that names the RefLog, Browse References, Delete Remote Tag and Submodule
  Update, Add and Diff dialogs and the Request Pull dialog. It has:
  - no `links` key;
  - `[lib]` with `test = false`, `doctest = false` and `bench = false`, and the same comment;
  - the feature `debug-info = ["koopagit-ui-common/debug-info"]`, and the same comment;
  - the dependencies `koopagit-ui-common.workspace = true` and `slint = "1.18"`;
  - the build dependency `slint-build = { version = "1.18", features = ["experimental-module-builds"] }`.
- `build.rs`: a copy of `koopagit-ui-refs`'s. It compiles `ui/dialogs.slint` with the same
  style choice (`cupertino` on macOS, `fluent` elsewhere) and the same `debug-info` handling.
- `src/lib.rs`: `slint::include_modules!();`, with a doc comment that names the dialogs and the
  four `.slint` files, says that the shared globals and structs come from
  `koopagit-ui-common`, and says that `koopagit-dialogs` re-exports everything here.
- `ui/refbrowse.slint`, `ui/subupdate.slint`, `ui/subadd.slint` and `ui/subdiff.slint`: moved
  from `crates/koopagit-ui/ui/` with `git mv`, with no change to their content. Their imports
  keep working:
  - `subupdate.slint` imports `RefCheckRow` from `"refbrowse.slint"`. Both files are in the
    same directory again.
  - `subdiff.slint` imports `KeyMenu` from `"../../koopagit-ui-common/ui/remote_widgets.slint"`
    (section 1 of `docs/ui-crates.md`, "Adjustments"). The new crate sits beside
    `koopagit-ui` under `crates/`, so the path is the same.
  - The other imports are from `"std-widgets.slint"` and `"@koopagit_ui_common"`.
- `ui/dialogs.slint` (new): the crate's root file. It has the same header comment as the root
  files of `koopagit-ui-commit` and `koopagit-ui-refs`, then the same
  `import { … } from "@koopagit_ui_common";` of all 9 shared globals and all 10 shared structs:
  `Theme, Colors, FileListBridge, ViewerStyle, ViewerKeys, SyntaxColors, DiffPane, PatchPane, KeyboardPrefs,`
  `FileRow, FileColumn, MenuLeaf, MenuSub, MenuBlock, DiffRow, TextSpan, Seg, RulerMark, UDiffLine`.
  It then has the four export lines that leave `koopagit-ui`'s root file, unchanged:
  - `export { RefLogDialog, BrowseRefsDialog, DeleteRemoteTagDialog, ReflogRow, RefRow, RefTreeRow, RefCheckRow } from "refbrowse.slint";`
  - `export { SubmoduleAddDialog, RequestPullDialog } from "subadd.slint";`
  - `export { SubmoduleDiffDialog } from "subdiff.slint";`
  - `export { SubmoduleUpdateDialog } from "subupdate.slint";`

### New crate `crates/koopagit-ui-files`

The same as `koopagit-ui-refbrowse`, with these differences:

- The name is `koopagit-ui-files`. The `description` and the doc comment in `src/lib.rs` name
  the File List, LFS Locks, Clean, Ignore, Working Tree, Create Repository and Input dialogs and
  the list progress window.
- `ui/files.slint` and `ui/listprogress.slint` move here with `git mv`, with no change to their
  content. Both import only from `"std-widgets.slint"` and `"@koopagit_ui_common"`.
- `ui/dialogs.slint` has the same header comment and the same import of the 9 globals and 10
  structs. Its exports are the two lines that leave `koopagit-ui`'s root file, unchanged:
  - `export { ListProgressDialog, ListProgressRow } from "listprogress.slint";`
  - `export { FileListDialog, LfsLocksDialog, CleanDialog, IgnoreDialog, WorkingTreeDialog, CreateRepoDialog, InputDialog } from "files.slint";`

### `crates/koopagit-ui`

- `ui/dialogs.slint`: the six export lines named above go. The import of the shared globals
  and structs stays as it is. Every other export stays, in its order.
- `Cargo.toml`: the `description` also says that the ref browsing and submodule dialogs live in
  `koopagit-ui-refbrowse` and the file list dialogs in `koopagit-ui-files`.

### `crates/koopagit-dialogs`

- `Cargo.toml`: the dependencies `koopagit-ui-refbrowse.workspace = true` and
  `koopagit-ui-files.workspace = true`, beside the other UI crates. The dev-dependencies
  `koopagit-ui-refbrowse = { workspace = true, features = ["debug-info"] }` and
  `koopagit-ui-files = { workspace = true, features = ["debug-info"] }`.
- `src/lib.rs`: `pub use koopagit_ui_refbrowse::*;` and `pub use koopagit_ui_files::*;`,
  beside the other five, in alphabetical order as now. The rest of the crate keeps reaching the
  types as `crate::X`. No other source file changes, unless the compiler shows that one must.

### Workspace

- `Cargo.toml`: `koopagit-ui-refbrowse` and `koopagit-ui-files` join
  `[workspace.dependencies]`. Each gets `[profile.dev.package.<name>] debug = false`, beside
  the other five entries. The workspace members are `crates/*`, so they need no change.
- `Cargo.lock`: updated by cargo for the two new crates and committed, so that the `--locked`
  commands pass. No new external package.

### `docs/architecture.md`

The crate list gains one line for each new crate, in the style of the lines for
`koopagit-ui-commit` and `koopagit-ui-refs`. The line for `koopagit-ui` stays as it is.

### `docs/ui-crates.md`

- **The opening table and paragraph** list the seven UI crates. The paragraph says that
  `koopagit-dialogs` depends on and re-exports all seven, and that every dialog crate depends
  only on `koopagit-ui-common`.
- **Section 1** names the new root files in the root file rule: `dialogs.slint` in
  `koopagit-ui`, `koopagit-ui-commit`, `koopagit-ui-refs`, `koopagit-ui-refbrowse` and
  `koopagit-ui-files`, and `log.slint` in `koopagit-ui-log`. "Adjustments" says that
  `subdiff.slint` is now in `koopagit-ui-refbrowse`, and that its `KeyMenu` import path is
  unchanged.
- **Section 2**: the `cargo clean -p` command names all seven UI crates.
- **Section 3** keeps its two tables and their text as they are. It gets a new table, "After
  the refbrowse and files split (#193)", with one row for each of the seven UI crates and one
  row for the largest `koopagit-dialogs` compile. The columns are the same as the other tables'.
  The text above the table states the date, the commit, the machine, the OS, rustc, the style
  (`cupertino`) and the job count (`-j3`). The whole `cargo test --no-run` and `cargo clippy`
  times are stated. A few bullets say what the numbers show, at least: whether each new crate
  stayed near 2 GB and near 8 MB of generated code, and what `koopagit-ui`'s generated size and
  test build peak are now.
- **Section 4** gets rows for the two new crates and new numbers for `koopagit-ui`, with
  `cupertino` and `fluent`, measured as before (see "How the build measures"). The sentence
  under the table states the date and this split (#193), and the `koopagit-ui` sizes before it.
- **Section 5** covers all seven UI crates. Each claim is checked again as the Verification
  section below says. The last claim names the generated `dialogs.rs` of the four dialog crates
  that #192 and #193 added, and says which of them re-export `FileRow` and `FileListBridge`.
- **Section 6**: the rows of `koopagit-ui-refbrowse` and `koopagit-ui-files` are marked
  "(done)", as the other finished rows are. Their measured peak stays the number from the
  recommendation's method. The first bullet also gives the numbers under cargo for the two new
  crates.

### Left alone

- `.github/workflows/*`, `breeze.yml`, `CONTRIBUTING.md` and `CLAUDE.md`. The commands stay
  `--workspace --all-targets`, and new crates join the workspace on their own.
- The content of the six moved `.slint` files.
- `CHANGELOG.md`: users see no change.
- `docs/divergences.md`: the split is internal, so it is not a difference from TortoiseGit.
- The specs and plans under `docs/superpowers/` and `docs/plans/` that name the old paths of the
  moved files. They are history.
- The other groups of section 6. Parts 3 and 4 move them.
- The Slint version: `1.18` in the manifests and `1.18.1` in `Cargo.lock`.

## How the build measures

As section 2 of `docs/ui-crates.md` says, on this macOS machine, with `cupertino` and `-j3`:

1. `cargo clean`, then
   `RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/test.log cargo test --workspace --locked --no-run -j3`.
2. `cargo clean -p` for each of the seven UI crates, then the same wrapper with
   `cargo clippy --workspace --all-targets --locked -j3 -- -D warnings`, logging to
   `/tmp/clippy.log`.
3. The generated size of each UI crate: the size of its `.rs` file in its `OUT_DIR`, with
   `debug-info`.
4. For section 4: one build without `debug-info` with each crate's normal style, and one with
   each UI crate's `build.rs` set to `fluent`. The `fluent` change is not committed.

The aim of about 8 MB of `cupertino` generated code and about 2 GB of peak memory per new crate
is an expectation, not a gate. If a crate needs more, `docs/ui-crates.md` says how much, and
section 6 says what that means for parts 3 and 4. The build does not regroup the files.

## Verification

- The contract's `verify` command passes:
  `cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked`.
  This includes the Slint UI tests in `koopagit-dialogs/tests` that query elements with
  `debug-info`.
- **One type per shared struct and global.** In the generated `dialogs.rs` of
  `koopagit-ui-refbrowse` and `koopagit-ui-files`, `FileRow`, `MenuBlock`, `Theme`,
  `FileListBridge` and `KeyboardPrefs` appear only as paths into `koopagit_ui_common`, where
  they appear at all. Neither file defines them.
- **`debug = false` holds.** In `cargo build --workspace -v`, the compile lines of
  `koopagit_ui_refbrowse` and `koopagit_ui_files` have no `-C debuginfo` flag.
- **`debug-info` reaches every UI crate in tests.** In `cargo test --workspace --no-run -v`, the
  compile lines of all seven UI crates have `--cfg 'feature="debug-info"'`.
- **No test harness for the UI crates.** `cargo test --workspace --no-run -v` compiles none of
  the seven UI crates with `--test`. `cargo clippy --workspace --all-targets -v` checks each of
  them once.
- **The dialogs look and work as before.** With
  `cargo run -p koopagit-proc -- /command:<name> /path:.`, the commands `reflog`, `refbrowse`,
  `subupdate`, `subadd`, `requestpull`, `repostatus`, `cleanup`, `lfslocks` and `repocreate`
  open their dialogs with the theme and layout of the base commit. The build skips this check
  when the machine cannot show a window, and says so.
- `docs/ui-crates.md` has the new table in section 3 and the changes to sections 1, 2, 4, 5 and
  6, with measured numbers and no gaps.

## To-dos

None.

## Decisions

### Decision 1: What is each new crate's root file?

- **A new `ui/dialogs.slint` in each crate.** It imports the shared globals and structs and
  exports the crate's dialogs, as the root files of `koopagit-ui-commit` and `koopagit-ui-refs`
  do.
- **One of the dialog files is the root**, as `log.slint` is in `koopagit-ui-log`. For example,
  `refbrowse.slint` imports the library's names and re-exports the submodule dialogs.

**Recommended:** a new `ui/dialogs.slint` in each crate.
**Chosen:** a new `ui/dialogs.slint` in each crate.
**Why:** part 1 settled this shape for crates of several dialog files. The same root file name
and build script in every dialog crate keep the root file rule in one obvious place, and the
dialog files move unchanged.

### Decision 2: Which shared names does each new root file import?

- **All 9 globals and 10 structs the library exports**, the same list as the other root files.
- **Only the names the crate's dialogs use.**

**Recommended:** all 9 globals and 10 structs.
**Chosen:** all 9 globals and 10 structs.
**Why:** the issue asks for every shared global and struct. A missing name gives the crate its
own copy of a type, and Slint reports no error: the mismatch shows up only in
`koopagit-dialogs`. `files.slint` uses `FileRow` and `FileColumn`, so a short list would be
easy to get wrong.

### Decision 3: How does section 3 of `docs/ui-crates.md` take the new numbers?

- **A new table for this split, below the other two.** Their numbers and text stay as they are.
- **Replace the table of part 1.** One fewer table, but the numbers that part 1's bullets
  discuss are gone.

**Recommended:** a new table for this split.
**Chosen:** a new table for this split.
**Why:** part 1 chose one table per part. Each table is one run on one commit, so its numbers
can be compared with each other, and the reader can see `koopagit-ui`'s peak go down from part
to part.

### Decision 4: Does section 4 (style) get new numbers?

- **Yes.** The build also measures the two new crates and the smaller `koopagit-ui` with
  `cupertino` and `fluent`, without `debug-info`.
- **No.** The issue names only sections 3 and 6.

**Recommended:** yes.
**Chosen:** yes.
**Why:** without new numbers, section 4's row for `koopagit-ui` describes a crate that no
longer exists in that form, and it would mislead parts 3 and 4. The two extra builds take a few
minutes.

### Decision 5: What happens if a new crate is larger than the aim?

- **Record it and keep the groups.** `docs/ui-crates.md` states the numbers, and section 6 says
  what they mean for parts 3 and 4.
- **Regroup the files in this item.** For example, move `listprogress.slint` to another crate
  if `koopagit-ui-files` is over 8 MB.

**Recommended:** record it and keep the groups.
**Chosen:** record it and keep the groups.
**Why:** the issue fixes the two groups, and section 6 measured them at 7.3 MB and 7.8 MB, under
the aim. A regroup would change which crate a later part creates, and that is a decision for a
person, not for the build.
