# UI split 4/4: the `koopagit-ui-extras` crate, and what stays in `koopagit-ui`

Issue: #195

## Goal

The last crate comes out of `koopagit-ui`, as section 6 of `docs/ui-crates.md` recommends:

- `koopagit-ui-extras` compiles `extras.slint`, `export.slint` and `repobrowser.slint`: the
  Export, Format Patch, Repository Browser, SVN DCommit, SVN Ignore, Send Mail, Commit Is On
  Refs, First Start and About dialogs.
- `koopagit-ui` keeps `settings.slint`, `bugtraqtest.slint`, `revgraph.slint`, `welcome.slint`,
  `askpass.slint`, `progress.slint`, `msgbox.slint` and `applypatch.slint`: the Settings, Bugtraq
  Regex Tester, Revision Graph, Welcome, Ask Pass, Progress, Message Box and Apply Patch dialogs.

The new crate follows `koopagit-ui-log`, and it is built the same way as the six dialog crates of
parts 1 to 3 (#192, #193 and #194, specs
`docs/superpowers/specs/2026-12-16-ui-split-1-4-koopagit-ui-commit-and-koop-design.md`,
`docs/superpowers/specs/2026-12-16-ui-split-2-4-koopagit-ui-refbrowse-and-k-design.md` and
`docs/superpowers/specs/2026-12-16-ui-split-3-4-koopagit-ui-diff-and-koopag-design.md`).
`koopagit-dialogs` depends on it and re-exports it. Every dialog looks and works as before, and
users see no change.

This is the last part of the split (#187). `docs/ui-crates.md` is rewritten to describe the
finished set of ten UI crates, with final measurements of the test, clippy and release builds.

## Changes

### New crate `crates/koopagit-ui-extras`

- `Cargo.toml`: a copy of `koopagit-ui-remote`'s, with the name `koopagit-ui-extras` and a
  `description` that names the Export, Format Patch, Repository Browser, SVN DCommit, SVN Ignore,
  Send Mail, Commit Is On Refs, First Start and About dialogs. It has:
  - no `links` key;
  - `[lib]` with `test = false`, `doctest = false` and `bench = false`, and the same comment;
  - the feature `debug-info = ["koopagit-ui-common/debug-info"]`, and the same comment;
  - the dependencies `koopagit-ui-common.workspace = true` and `slint = "1.18"`;
  - the build dependency `slint-build = { version = "1.18", features = ["experimental-module-builds"] }`.
- `build.rs`: a copy of `koopagit-ui-remote`'s. It compiles `ui/dialogs.slint` with the same
  style choice (`cupertino` on macOS, `fluent` elsewhere) and the same `debug-info` handling.
- `src/lib.rs`: `slint::include_modules!();`, with a doc comment that names the dialogs and the
  three `.slint` files, says that the shared globals and structs come from `koopagit-ui-common`,
  and says that `koopagit-dialogs` re-exports everything here.
- `ui/extras.slint`, `ui/export.slint` and `ui/repobrowser.slint`: moved from
  `crates/koopagit-ui/ui/` with `git mv`, with no change to their content. Their imports keep
  working:
  - `extras.slint` uses `@image-url("../../koopagit-ui-common/ui/images/koopagit.png")`. The new
    crate sits beside `koopagit-ui` under `crates/`, so the path is the same and stays as it is.
  - The other imports are from `"std-widgets.slint"` and `"@koopagit_ui_common"`. None of the
    three files imports a file that stays in `koopagit-ui`, and no file that stays imports any of
    them.
- `ui/dialogs.slint` (new): the crate's root file. It has the same header comment as the root
  files of the other dialog crates, then the same `import { … } from "@koopagit_ui_common";` of
  all 9 shared globals and all 10 shared structs:
  `Theme, Colors, FileListBridge, ViewerStyle, ViewerKeys, SyntaxColors, DiffPane, PatchPane, KeyboardPrefs,`
  `FileRow, FileColumn, MenuLeaf, MenuSub, MenuBlock, DiffRow, TextSpan, Seg, RulerMark, UDiffLine`.
  It then has the three export lines that leave `koopagit-ui`'s root file, unchanged and in the
  order they have there:
  - `export { ExportDialog, FormatPatchDialog } from "export.slint";`
  - `export { RepoBrowserDialog, TreeNodeRow, RepoEntryRow } from "repobrowser.slint";`
  - `export { SvnDcommitDialog, SvnIgnoreDialog, SendMailDialog, MailPatchRow, CommitIsOnRefsDialog, FirstStartDialog, AboutDialog } from "extras.slint";`

### `crates/koopagit-ui`

The crate keeps its name and its root file.

- `ui/dialogs.slint`: the three export lines named above go. The import of all 9 shared globals
  and all 10 shared structs stays as it is, even for the names the remaining dialogs do not use
  (the root file rule, section 1 of `docs/ui-crates.md`). The other eight exports stay, in their
  order. The header comment stays.
- `Cargo.toml`: the `description` no longer lists where the other dialogs went. It says that the
  crate holds the Settings, Bugtraq Regex Tester, Revision Graph, Welcome, Ask Pass, Progress,
  Message Box and Apply Patch dialogs' Slint markup, compiled to Rust in a crate of its own so
  Rust edits in `koopagit-dialogs` do not recompile the generated code, and that the other
  dialogs live in the other `koopagit-ui-*` crates (see `docs/ui-crates.md`).
- `src/lib.rs`: the doc comment names the eight dialogs this crate holds.

### `crates/koopagit-dialogs`

- `Cargo.toml`: the dependency `koopagit-ui-extras.workspace = true`, after the other UI crates.
  The dev-dependency `koopagit-ui-extras = { workspace = true, features = ["debug-info"] }`,
  after the others.
- `src/lib.rs`: `pub use koopagit_ui_extras::*;`, beside the other nine, in alphabetical order as
  now (after `koopagit_ui_diff`). The rest of the crate keeps reaching the types as `crate::X`.
  No other source file changes, unless the compiler shows that one must.

### Workspace

- `Cargo.toml`: `koopagit-ui-extras` joins `[workspace.dependencies]`, after
  `koopagit-ui-remote`. It gets `[profile.dev.package.koopagit-ui-extras] debug = false`, after
  the other nine entries. The workspace members are `crates/*`, so they need no change.
- `Cargo.lock`: updated by cargo for the new crate and committed, so that the `--locked` commands
  pass. No new external package.

### `docs/architecture.md`

- A new line for `crates/koopagit-ui-extras`, after `koopagit-ui-remote`'s, in the style of the
  other dialog crates' lines: "the Export, Format Patch, Repository Browser, SVN, Send Mail,
  Commit Is On Refs, First Start and About dialogs' Slint markup".
- The line for `crates/koopagit-ui` no longer says "the dialogs that are not yet in a crate of
  their own". It names its dialogs: the Settings, Bugtraq Regex Tester, Revision Graph, Welcome,
  Ask Pass, Progress, Message Box and Apply Patch dialogs' Slint markup.

### `docs/ui-crates.md`

The document is rewritten to describe the finished set of crates. It no longer reads as a
prototype with a plan. Its sections become:

- **The opening.** The table lists all ten UI crates. The `koopagit-ui` row names its eight
  dialogs, not "every dialog that is not yet in a crate of its own". A `koopagit-ui-extras` row
  names its three files and nine dialogs. The paragraph says that `koopagit-dialogs` depends on
  and re-exports all ten, and that every dialog crate depends only on `koopagit-ui-common`, so
  cargo can compile all nine dialog crates in parallel (with `-j3`, three at a time).
- **1. How the UI crates fit together.** The content stays, written as a description of how the
  crates work, not of how they came to be:
  - The root file rule names `dialogs.slint` in `koopagit-ui` and in the seven dialog crates
    (`koopagit-ui-commit`, `koopagit-ui-refs`, `koopagit-ui-refbrowse`, `koopagit-ui-files`,
    `koopagit-ui-diff`, `koopagit-ui-remote` and `koopagit-ui-extras`), and `log.slint` in
    `koopagit-ui-log`. It keeps the sentence that `koopagit-ui`'s root file imports every shared
    global and struct by name, even where its dialogs do not use them.
  - "Adjustments to the plan" becomes "Details". Each point states where things are now: the four
    users of `KeyMenu` and their crates, the image and font paths (`extras.slint` in
    `koopagit-ui-extras`, `welcome.slint` in `koopagit-ui`, `commit.slint` in
    `koopagit-ui-commit`), each crate's own `Palette`, and `NoticeBar` in the common crate. The
    "is now in" and "its path is unchanged" wording about earlier parts goes.
- **2. How to measure.** The `cargo clean -p` command names all ten UI crates. A new command
  measures the release build (see "How the build measures", step 4). The paragraph about
  `cupertino` on a machine that is not macOS says to set it in all ten `build.rs` files. A
  paragraph says how the whole build's peak is measured (step 6 below). The note about
  `koopagit-shell` and `--exclude koopagit-shell` stays.
- **3. The measurements.** One table, "The ten UI crates", replaces the four tables that are
  there now. It has the columns of today's tables (generated `.rs`, `cargo test --no-run` peak
  and time, `cargo clippy` peak and time) and these rows:
  - "Base: `koopagit-ui` before the split (all markup)", measured on commit `7c96165`;
  - one row for each of the ten UI crates;
  - "Largest `koopagit-dialogs` compile", before the split and after it.

  The text above the table states the date, the commit, the machine, the OS, rustc, the style
  (`cupertino`) and the job count (`-j3`). Under the table:
  - the whole `cargo test --no-run` time, before the split and after it;
  - the whole build's peak memory (step 6), before the split and after it, for the test build;
  - a few bullets that say what the numbers show, at least: whether each UI crate's test build
    stays at or under about 2 GB, with `koopagit-ui-log` the one exception at about 2.6 GB; how
    the ten crates' total generated code compares with the base; and whether three compiles
    together fit the 7 GB of a hosted macOS runner.

  A second table, "The release build", follows. It has one row for each of the ten UI crates,
  one for `koopagit-dialogs` and one for the largest other compile, with the columns "peak" and
  "time", before the split and after it. Under it: the whole `cargo build --release` wall time
  and the whole build's peak memory (step 6), before and after, and one sentence that recalls the
  Release workflow's macOS arm64 job: 37 minutes before the split, 16.5 minutes of it in
  `koopagit-ui` (run 49779665505). The release build's generated code is without `debug-info`,
  so its sizes are the ones of section 4.
- **4. Style.** The table gets a row for `koopagit-ui-extras` and new numbers for `koopagit-ui`,
  with `cupertino` and `fluent`, measured as before (step 7). The sentence under the table
  states the date and this split (#195), and `koopagit-ui`'s sizes before it. The paragraph that
  compares the two styles is updated to the new numbers.
- **5. The settings that carry over.** It covers all ten UI crates. Each claim is checked again
  as the Verification section below says. The last claim names the generated `dialogs.rs` of
  the seven dialog crates, and says which of them re-export `FileRow` and `FileListBridge`.
- **6. The split.** The recommendation becomes a record of what was done. The table lists every
  crate with its `.slint` files, its generated size and peak as section 6 predicted them, and its
  generated size and test build peak under cargo from section 3. The bullets say, in the past
  tense, what was predicted and how it turned out: the per-crate memory, the extra generated
  code because each crate compiles the shared widgets it uses, and the Log crate, which stays at
  about 2.6 GB because the Log dialog alone is 11.2 MB of generated code. A last subsection,
  "Adding a dialog", keeps the rules that still apply: keep each crate at about 8 MB of
  `cupertino` generated code or less, keep `subupdate` and `refbrowse` in one crate, and the
  checklist for a new UI crate (its own `build.rs`, no `links` key, `[lib] test = false`,
  `doctest = false`, `bench = false`, a `debug-info` feature that turns on
  `koopagit-ui-common/debug-info`, a dev-profile `debug = false` entry, a root file that imports
  every shared global and struct from `"@koopagit_ui_common"`, and a dependency, a dev-dependency
  feature and a re-export in `koopagit-dialogs`).
- **7. Measurements during the split.** The four tables that section 3 has today, with their
  text, move here without change to their numbers: "After the Log split" (today's first table),
  and the tables of #192, #193 and #194. A sentence at the top says that these are earlier runs,
  on the machines each names, and that section 3 has the final numbers. Their headings become
  subsection headings of section 7, and references in their text to "the first table" or "the
  tables above" are fixed so they still point at the right table.

### Left alone

- `.github/workflows/*`, `breeze.yml`, `CONTRIBUTING.md` and `CLAUDE.md`. The commands stay
  `--workspace --all-targets`, and the new crate joins the workspace on its own.
- `scripts/package-release.sh`: it builds `-p koopagit-shell -p koopagit-proc -p koopagit-merge
  -p koopagit-askpass`, and `koopagit-ui-extras` comes in through `koopagit-dialogs`.
- `scripts/rustc-peak-rss.sh`: it already measures on macOS and on Linux, and works for any cargo
  command.
- The content of the three moved `.slint` files, and the header comment of the root files.
- The `[profile.release]` settings: the workspace has none, and this item does not add any.
- `CHANGELOG.md`: users see no change.
- `docs/divergences.md`: the split is internal, so it is not a difference from TortoiseGit.
- The specs and plans under `docs/superpowers/` and `docs/plans/` that name the old paths of the
  moved files. They are history.
- The Slint version: `1.18` in the manifests and `1.18.1` in `Cargo.lock`.

## How the build measures

As section 2 of `docs/ui-crates.md` says, with `cupertino` and `-j3`, from a clean target
directory, on the machine the build runs on. Every run is done twice: on the finished branch, and
on the base `7c96165` (main before the split) in a separate worktree and target directory, on the
same machine.

1. **The style.** On macOS, every UI crate already uses `cupertino`. On any other OS, the
   `build.rs` of every UI crate is set to `cupertino` for steps 2 to 6 (ten files on the branch,
   one on the base), and the change is not committed. Clippy then reports `if_same_then_else` for
   the `if` in each `build.rs`; it is allowed for the measurement as well. `scripts/rustc-peak-rss.sh`
   needs `/usr/bin/time`; without it the log stays empty, and the build installs GNU time or
   reports that it cannot measure.
2. **Test build.** `cargo clean`, then
   `RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/test.log cargo test --workspace --locked --no-run -j3`.
   On Linux, add `--exclude koopagit-shell` (section 2).
3. **Clippy.** `cargo clean -p` for each UI crate (ten on the branch, `koopagit-ui` on the base),
   then the same wrapper with
   `cargo clippy --workspace --all-targets --locked -j3 -- -D warnings`, logging to
   `/tmp/clippy.log`. On Linux, add `--exclude koopagit-shell`.
4. **Release build.** `cargo clean`, then the same wrapper with
   `cargo build --release --locked -j3 -p koopagit-shell -p koopagit-proc -p koopagit-merge -p koopagit-askpass`,
   logging to `/tmp/release.log`. This is the build of `scripts/package-release.sh` for the
   host's target, without `--target`. The wall time of the whole command is measured with `time`.
5. **Generated sizes.** The size of each UI crate's `.rs` file in its `OUT_DIR` after step 2,
   with `debug-info`.
6. **The whole build's peak.** During steps 2 and 4, a shell loop that is not committed adds up,
   once a second, the resident memory of every process descended from the `cargo` process (the
   compilers, the build scripts and the linker), and keeps the highest sum. This is the number
   that has to fit the 7 GB of a hosted macOS runner. The largest single compile comes from the
   wrapper's log, as before.
7. **For section 4**, on the branch only: one `cargo check` of the ten UI crates without
   `debug-info` with `cupertino`, and one with every UI crate's `build.rs` set to `fluent`.
   Neither change is committed.

The aim of about 8 MB of `cupertino` generated code and about 2 GB of peak memory for the new
crate and for what stays in `koopagit-ui` is an expectation, not a gate. Section 6 measured the
groups at 8.1 MB and 1768 MB (extras) and 6.9 MB and 1505 MB (`koopagit-ui`). If a crate needs
more, `docs/ui-crates.md` says how much and by how far it misses the goal. The build does not
regroup the files.

## Verification

- The contract's `verify` command passes:
  `cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked`.
  This includes the Slint UI tests in `koopagit-dialogs/tests` that query elements with
  `debug-info`, among them `keyboard_misc`, `keyboard_log` and `no_help_button`, which open the
  moved dialogs.
- **One type per shared struct and global.** In the generated `dialogs.rs` of
  `koopagit-ui-extras` and of `koopagit-ui`, `FileRow`, `MenuBlock`, `Theme`, `FileListBridge`
  and `KeyboardPrefs` appear only as paths into `koopagit_ui_common`, where they appear at all.
  Neither file defines them.
- **`debug = false` holds.** In `cargo build --workspace -v`, the compile lines of all ten UI
  crates have no `-C debuginfo` flag.
- **`debug-info` reaches every UI crate in tests.** In `cargo test --workspace --no-run -v`, the
  compile lines of all ten UI crates have `--cfg 'feature="debug-info"'`.
- **No test harness for the UI crates.** `cargo test --workspace --no-run -v` compiles none of
  the ten UI crates with `--test`. `cargo clippy --workspace --all-targets -v` checks each of them
  once.
- **The dialogs look and work as before.** With
  `cargo run -p koopagit-proc -- /command:<name> /path:.`, the commands `export`, `formatpatch`,
  `repobrowser`, `svndcommit`, `svnignore`, `sendmail`, `commitisonrefs`, `firststart` and
  `about`, and also `settings` and `revisiongraph` from what stays, open their dialogs with the
  theme and layout of the base commit. The About and First Start dialogs show the KoopaGit
  image. The build skips this check when the machine cannot show a window, and says so.
- **`docs/ui-crates.md` describes the finished state.** It has the sections listed above, with
  measured numbers and no gaps. A search for "not yet", "the plan", "Part 4" and "parts 2 to 4"
  finds them only in section 7's history.

## To-dos

None.

## Decisions

### Decision 1: What is the new crate's root file?

- **A new `ui/dialogs.slint`.** It imports the shared globals and structs and exports the
  crate's dialogs, as the root files of the other dialog crates do.
- **One of the dialog files is the root**, as `log.slint` is in `koopagit-ui-log`.

**Recommended:** a new `ui/dialogs.slint`.
**Chosen:** a new `ui/dialogs.slint`.
**Why:** parts 1 to 3 settled this shape for crates of several dialog files. The same root file
name and build script in every dialog crate keep the root file rule in one obvious place, and
the three dialog files move unchanged.

### Decision 2: Which shared names does the new root file import, and does `koopagit-ui`'s import shrink?

- **All 9 globals and 10 structs in both root files**, the same list as every other root file.
- **Only the names each crate's dialogs use.**

**Recommended:** all 9 globals and 10 structs in both.
**Chosen:** all 9 globals and 10 structs in both.
**Why:** the issue asks for it, and a missing name gives the crate its own copy of a type with no
error from Slint: the mismatch shows up only in `koopagit-dialogs`. The full list costs nothing,
because the crate generates no code for library types.

### Decision 3: Does `koopagit-ui` keep its name?

- **Keep `koopagit-ui`.** Only its description, its doc comment and its line in
  `docs/architecture.md` change.
- **Rename it** to a name that says what it holds, such as `koopagit-ui-misc`.

**Recommended:** keep `koopagit-ui`.
**Chosen:** keep `koopagit-ui`.
**Why:** the issue says what stays in `koopagit-ui`. A rename touches `koopagit-dialogs`, the
workspace, the docs and every reader's habits, for a crate whose eight dialogs have no common
name anyway.

### Decision 4: What is the base of the final measurements?

- **Main before the whole split (`7c96165`), on the same machine.** The final table shows the
  split's effect from start to end on one machine.
- **Main before this part (`c92649c`).** Shows only what part 4 changed.
- **No base run.** Compare with the earlier tables' numbers.

**Recommended:** main before the whole split.
**Chosen:** main before the whole split.
**Why:** the document now records the finished split, and its reader asks what the split did,
not what part 4 did. Part 4's own change is seen in the generated sizes, which do not depend on
the machine and can be compared with the #194 table in section 7. Peak memory depends on the OS
and the compiler, so before and after must come from one machine. The release peak has never
been measured, so it has no other base.

### Decision 5: How is the whole build's peak memory measured?

- **The largest single compile only**, from the wrapper's log, as the earlier tables did.
- **The largest single compile, and the highest sum over every running process of the build**,
  sampled once a second by a loop that is not committed.
- **A new committed script** that measures the sum.

**Recommended:** the largest single compile, and the sampled sum.
**Chosen:** the largest single compile, and the sampled sum.
**Why:** the issue asks for the release build's peak, and what limits a hosted runner is what
three parallel compiles need together. The earlier tables left that question open ("not measured
here"). A one-second sample can miss a short spike, but the large compiles last tens of seconds.
A committed script would be one more tool to keep for a number measured once.

### Decision 6: What happens to the four tables of section 3?

- **Move them, unchanged, to a new section 7, "Measurements during the split".** Section 3 has
  only the final numbers.
- **Delete them.** The final table replaces them.
- **Keep them in section 3 and add a fifth table.**

**Recommended:** move them to section 7.
**Chosen:** move them to section 7.
**Why:** the issue asks for a document that describes the finished state, so the final numbers
lead. The earlier tables still explain why the groups look as they do, such as the memory per MB
of generated code and the spread between runs, and section 6's record points at them.

### Decision 7: Does section 4 (style) get new numbers?

- **Yes**, for `koopagit-ui-extras` and the smaller `koopagit-ui`, with `cupertino` and `fluent`.
- **No.** The issue does not name section 4.

**Recommended:** yes.
**Chosen:** yes.
**Why:** without them, section 4's row for `koopagit-ui` describes a crate that no longer exists
in that form, and the finished document would be wrong. The two builds take a few minutes, and
the sizes do not depend on the machine.

### Decision 8: What happens if a crate is above the aim?

- **Record it and keep the groups.** `docs/ui-crates.md` states the numbers and how far they miss
  the goal.
- **Regroup the files in this item.**

**Recommended:** record it and keep the groups.
**Chosen:** record it and keep the groups.
**Why:** the issue fixes the groups, and section 6 measured both at under 1.8 GB. A regroup would
be a new decision for a person, after they see the numbers.
