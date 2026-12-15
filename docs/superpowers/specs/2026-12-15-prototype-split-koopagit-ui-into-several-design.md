# Prototype: split koopagit-ui into several Slint crates so no compile needs more than ~2 GB

Issue: #187

## Goal

Two new crates come out of `koopagit-ui`:

- `koopagit-ui-common` holds the shared Slint files: the theme, the window frame, the keys, the
  shared widgets, and every global and struct that more than one dialog uses.
- `koopagit-ui-log` holds `log.slint`: the Log dialog, the Statistics dialog and the Notes dialog.

`koopagit-ui` keeps every other dialog. `koopagit-dialogs` uses all three crates. Each shared
struct and global is one Rust type, defined in `koopagit-ui-common`. No code converts between
copies of a type. Users see no change.

The build measures the peak memory of each crate's compile and records it in a new document,
`docs/ui-crates.md`. That document also recommends how to split the rest of `koopagit-ui`, or
says why not to.

The remaining `koopagit-ui` still needs more than 2 GB after this item. Only the Log dialog
leaves it here. The recommendation covers the rest, and later items do that work.

## How Slint 1.18 shares types between crates

This was read in the source of `slint-build` 1.18.1 and `i-slint-compiler` 1.18.1 in the cargo
registry. The build checks it in practice.

- `slint-build`'s feature `experimental-module-builds` adds
  `CompilerConfiguration::as_library(name)`. A crate built this way prints the cargo metadata
  `SLINT_LIBRARY_NAME`, `SLINT_LIBRARY_PACKAGE` and `SLINT_LIBRARY_SOURCE` (its entry `.slint`
  file).
- Cargo passes that metadata to the build scripts of direct dependents only when the library
  crate's manifest has a `links` key. A dependent sees it as `DEP_<LINKS>_SLINT_LIBRARY_*`.
- In a dependent, `import { X } from "@<name>"` loads the library's entry file. The compiler
  looks for `DEP_<NAME uppercased>_SLINT_LIBRARY_NAME`, and the name must equal `<name>`
  exactly. So the `links` value, the `as_library` name and the import name are the same string,
  with no `-` in it.
- Only the **root** `.slint` file's imports count (`passes/collect_libraries.rs`). Each export of
  the library that the root imports from is then matched by name in the whole compile:
  - A struct or enum with that name is not generated. The generated code uses
    `koopagit_ui_common::<Name>` instead.
  - A global with that name is not generated. The generated code uses the library's global type,
    and implements `slint::Global<'_, Dialog>` for it, once for each of the crate's own dialogs.
    The existing generic code, such as `for<'a> DiffPane<'a>: slint::Global<'a, C>`, keeps
    working.
  - Components (widgets) are not shared as Rust types. Each crate compiles the widgets it uses
    from the library's `.slint` source. The shared widget code is therefore compiled once per
    crate that uses it.
- In library mode, every exported component keeps its export, even one that does not inherit
  `Window` (`passes/check_public_api.rs`). The common crate may therefore generate code for the
  widgets its entry file exports. The measurement shows how much this costs.

## Changes

### New crate `crates/koopagit-ui-common`

- `Cargo.toml`:
  - `links = "koopagit_ui_common"`.
  - `[lib]` with `test = false`, `doctest = false` and `bench = false`, and the same comment as
    `koopagit-ui`'s.
  - Feature `debug-info = []`.
  - Dependency `slint = "1.18"`.
  - Build dependency `slint-build = { version = "1.18", features = ["experimental-module-builds"] }`.
- `build.rs`: the same style choice and `debug-info` handling as `koopagit-ui`'s today, plus
  `.as_library("koopagit_ui_common")`. It compiles `ui/lib.slint`.
- `src/lib.rs`: `slint::include_modules!();` and a doc comment that says what the crate holds.
- `ui/`: these files move here from `crates/koopagit-ui/ui/` with `git mv`, so their history
  follows them:
  `theme.slint`, `window.slint`, `keys.slint`, `common.slint`, `dynmenu.slint`,
  `splitter.slint`, `diffpane.slint`, `patchpane.slint`, `remote_widgets.slint`,
  `choose.slint`, and the directories `fonts/` and `images/`.
- `ui/notice.slint` (new): the `NoticeBar` component, moved out of `msgbox.slint` unchanged.
  `MessageBox` stays in `koopagit-ui`'s `msgbox.slint`, which imports `NoticeBar` from the
  library.
- `ui/lib.slint` (new): the library's entry file. It exports every global, struct and widget that
  a file outside the crate imports today. The globals are `Theme`, `Colors`, `FileListBridge`,
  `ViewerStyle`, `ViewerKeys`, `SyntaxColors`, `DiffPane`, `PatchPane` and `KeyboardPrefs`. The
  structs include `FileRow`, `FileColumn`, `MenuLeaf`, `MenuSub`, `MenuBlock`, `DiffRow`,
  `TextSpan`, `Seg`, `RulerMark` and `UDiffLine`. The widgets include `KoopaWindow`,
  `DialogKeys`, `SpaceActivate`, `FileList`, `NoticeBar`, `Splitter`, `DiffPaneView`,
  `PatchPaneView`, `DynMenuArea`, `EditCombo`, `TriCheck`, `ChooseVersion` and `Radio`. The full
  list is whatever the moved files' importers name.

### New crate `crates/koopagit-ui-log`

- `Cargo.toml`: like `koopagit-ui`'s, with no `links` key. It depends on `koopagit-ui-common`
  and `slint`. Its `debug-info` feature is `["koopagit-ui-common/debug-info"]`. Its build
  dependency is `slint-build` with `experimental-module-builds`.
- `build.rs`: the same style choice and `debug-info` handling. It compiles `ui/log.slint`, not as
  a library.
- `src/lib.rs`: `slint::include_modules!();`.
- `ui/log.slint`: moved here with `git mv`. It is this crate's root file. Its imports of shared
  files become one `import { … } from "@koopagit_ui_common";`. The import from `std-widgets.slint`
  stays.

### `crates/koopagit-ui`

- `Cargo.toml`: depends on `koopagit-ui-common`. The build dependency gets
  `experimental-module-builds`. The `debug-info` feature becomes
  `["koopagit-ui-common/debug-info"]`. The `description` says that the shared files and the Log
  dialog live in their own crates.
- `ui/dialogs.slint` (the root file):
  - It no longer exports anything from `log.slint`, `common.slint`, `viewers.slint`'s
    re-exported globals and structs, `dynmenu.slint`, `keys.slint`, `theme.slint` or
    `patchpane.slint`. Those types now come from `koopagit-ui-common` or `koopagit-ui-log`.
  - It gains an `import { … } from "@koopagit_ui_common";` that names every shared global and
    struct its dialogs use. This import is what makes the compiler use the library's types
    (see above). It is needed even though the other files import from the library too.
- Every other `.slint` file in `ui/` that imported a moved file imports from
  `"@koopagit_ui_common"` instead.
- `extras.slint` and `welcome.slint` refer to the logo as
  `@image-url("../../koopagit-ui-common/ui/images/koopagit.png")`. `commit.slint` imports the
  font from `../../koopagit-ui-common/ui/fonts/CascadiaCode-Regular.ttf`, if it still needs its
  own import after the split.

### `crates/koopagit-dialogs`

- `Cargo.toml`: normal dependencies on `koopagit-ui-common` and `koopagit-ui-log`. The
  dev-dependencies turn on `debug-info` for all three UI crates.
- `src/lib.rs`: `pub use koopagit_ui::*;`, `pub use koopagit_ui_common::*;` and
  `pub use koopagit_ui_log::*;`. The rest of the crate keeps reaching the types as `crate::X`.
  No other source file changes, except where the compiler shows that a change is needed.
- `src/menus/mod.rs`: the generated `dynmenu.slint` path and the stale-file message name
  `koopagit-ui-common/ui/dynmenu.slint`. This includes the module's doc comment.
- `tests/diffpane.rs`: the `Splitter` import path becomes
  `../koopagit-ui-common/ui/splitter.slint`.

### Workspace and other files

- `Cargo.toml`: `koopagit-ui-common` and `koopagit-ui-log` join `[workspace.dependencies]`. Each
  gets `[profile.dev.package.<name>] debug = false`, under the existing comment.
  The workspace members are `crates/*`, so they need no change.
- `Cargo.lock`: updated by cargo for the two new crates. No new external package.
- `README.md`: the font paths name `crates/koopagit-ui-common/ui/fonts/`.
- `.gitattributes`: the comment names `koopagit-ui-common/ui/dynmenu.slint`.
- `docs/architecture.md`: the crate list gains `koopagit-ui`, `koopagit-ui-common` and
  `koopagit-ui-log`, one line each.

### New script `scripts/rustc-peak-rss.sh`

A `RUSTC_WRAPPER` that runs the compiler and logs its peak memory. It works on macOS and on Linux.

- It runs its arguments as the command. It leaves the command's stdout, stderr and exit code
  unchanged, because cargo reads the compiler's messages from them.
- For each call it appends one line to the file named by `KOOPAGIT_RSS_LOG`: the crate name
  (from `--crate-name`), whether it was a test build (`--test`), the peak resident memory in MB,
  and the wall time in seconds. Without `KOOPAGIT_RSS_LOG` it logs nothing.
- Under `cargo clippy`, cargo calls the wrapper with `clippy-driver` as the command, so the same
  script measures clippy.
- A comment at the top shows how to use it.

### New document `docs/ui-crates.md`

It records:

1. **How the UI crates fit together:** the library name, the `links` key, the rule that a root
   file imports from `"@koopagit_ui_common"`, and that widgets are compiled once per crate.
   It also says that the feature is experimental in Slint, and that a Slint update can break
   it. The build must be checked on each Slint update.
2. **How to measure:** the commands below, with `scripts/rustc-peak-rss.sh`.
3. **The measurements:** a table with one row per UI crate, and one row for the largest
   `koopagit-dialogs` compile. The columns are the generated `.rs` size, the peak memory and the
   time, for `cargo test --no-run` and for `cargo clippy`. The base commit, measured the same
   way, is the first row. The machine, the OS, the style, the job count and the date are stated.
4. **Style:** the generated size of each UI crate with `cupertino` and with `fluent`.
5. **The settings that carry over:** that each UI crate has `debug = false` in the dev profile,
   that `debug-info` reaches each crate in test builds, and that `[lib] test = false` holds for
   each. Each claim names the check from the Verification section that shows it.
6. **The recommendation:** the crate groups for the rest of `koopagit-ui`, by `.slint` file,
   with the expected size of each. It uses the issue's per-dialog sizes and the measured memory
   per MB of generated code. The aim is about 2 GB or less per crate. If the measurements show
   that a split does not pay, the document says why instead.

## How the build measures

On this macOS machine, with the `cupertino` style and `-j3`, as in the issue:

1. **Base commit first.** Before any change: `cargo clean`, then
   `RUSTC_WRAPPER=scripts/rustc-peak-rss.sh KOOPAGIT_RSS_LOG=<file> cargo test --workspace --locked --no-run -j3`.
   Then `cargo clean -p koopagit-ui`, and the same with
   `cargo clippy --workspace --all-targets --locked -j3 -- -D warnings`. The script is written
   first, outside of git history if need be, so that it can measure the base commit.
2. **After the split:** the same two runs, from a clean target directory. Before the clippy run,
   `cargo clean -p` removes each of the three UI crates.
3. **Generated size:** the size of each UI crate's generated file in its `OUT_DIR`.
4. **Fluent:** each UI crate's `build.rs` is set to `fluent` for one build, and its generated
   size is recorded. This change is not committed.

The aim of about 2 GB for `koopagit-ui-common` and `koopagit-ui-log` is an expectation, not a
gate. The issue's numbers predict about 1.7 GB for the Log crate (11.6 MB of generated code). If
a crate needs more, the document says how much and why, and the recommendation takes it into
account.

## When library mode does not work

The build tries the approach above first. It may adjust the details, such as which names the
root file imports, or wrapping `include_modules!` in a module to allow a lint on generated
names. It records each such adjustment in `docs/ui-crates.md`.

If no adjustment gives one shared Rust type for the shared structs and globals, the build stops.
It commits no split. It writes `docs/ui-crates.md` with what failed (the compiler error and what
was tried) and the base-commit measurements. Then it ends with a question: should a later item
take the fallback, with duplicate types and conversions in `koopagit-dialogs`? The build does not
start that fallback itself.

## Left alone

- `.github/workflows/*`, `breeze.yml`'s `verify`, `CONTRIBUTING.md` and `CLAUDE.md`. The commands
  stay `--workspace --all-targets`, and new crates join the workspace on their own.
- `CHANGELOG.md`: users see no change.
- `docs/divergences.md`: the split is internal, so it is not a difference from TortoiseGit.
- Splitting the other dialogs out of `koopagit-ui`. The recommendation proposes it, and later
  items do it.
- Merging the 36 integration tests in `koopagit-dialogs/tests` into one binary, and the runner
  type. The issue leaves both out.
- The Slint version. It stays `1.18` in the manifests and `1.18.1` in `Cargo.lock`.

## Verification

- The contract's `verify` command passes:
  `cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked`.
  This includes the Slint UI tests in `koopagit-dialogs/tests` that query elements with
  `debug-info`.
- **One type per shared struct and global.** In `koopagit-ui-log`'s and `koopagit-ui`'s generated
  files, `FileRow`, `FileListBridge`, `Theme` and `DiffPane` appear only as paths into
  `koopagit_ui_common`. Neither file defines them. `koopagit-dialogs` compiles with
  `FileListMenu::install(&dlg.global::<FileListBridge>(), …)` for both the Log dialog and the
  Commit dialog, with no change to that call.
- **`debug = false` holds.** In `cargo build -v`, the compile lines of `koopagit_ui_common`,
  `koopagit_ui_log` and `koopagit_ui` have no `-C debuginfo=` flag above 0.
- **`debug-info` reaches every UI crate in tests.** In `cargo test -p koopagit-dialogs --no-run -v`,
  the compile lines of all three UI crates have `--cfg 'feature="debug-info"'`.
- **No test harness for the UI crates.** `cargo test --workspace --no-run -v` compiles none of the
  three UI crates with `--test`. `cargo clippy --workspace --all-targets -v` compiles each of them
  once.
- **The dialogs look and work as before.** `cargo run -p koopagit-proc -- /command:log /path:.` opens
  the Log window. `cargo run -p koopagit-proc -- /command:commit /path:.` opens the Commit window. Both show the theme,
  the file list and the diff pane as on the base commit.
- `docs/ui-crates.md` has every section listed above, with measured numbers and no gaps.

## To-dos

None.

## Decisions

### Decision 1: How do the crates share the Slint structs and globals?

- **Slint's library mode.** `koopagit-ui-common` is built with `as_library`. The other crates
  import from `"@koopagit_ui_common"` and use its Rust types. `koopagit-dialogs` needs no
  conversions. The feature is experimental and can change in a Slint update.
- **Each crate compiles the shared files itself.** Each crate gets its own `FileRow`,
  `FileListBridge`, `Theme` and so on. `koopagit-dialogs` needs conversions or traits for every
  shared type in 9 or more source files, and generic code over each global.

**Recommended:** Slint's library mode.
**Chosen:** Slint's library mode.
**Why:** the issue asks for it and names the fallback only for when library mode fails. The
compiler source shows that library mode shares structs and globals by Rust type. If the build
shows otherwise, it stops and asks before it starts the fallback.

### Decision 2: Where do the `.slint` files live?

- **Each crate owns its files.** The shared files move to `koopagit-ui-common/ui/`, and
  `log.slint` moves to `koopagit-ui-log/ui/`. Other crates reach shared files only through
  `"@koopagit_ui_common"`. Four paths elsewhere change (the generated menu file, a test, the
  README and `.gitattributes`). Two images and maybe one font import refer across crates by a
  relative path.
- **All files stay in `koopagit-ui/ui/`.** Each new crate's `build.rs` compiles an entry file in
  that directory. Fewer paths change. But one directory then belongs to three crates, and it is
  not clear which crate a file belongs to.

**Recommended:** each crate owns its files.
**Chosen:** each crate owns its files.
**Why:** the recommendation will split `koopagit-ui` into 6 to 8 crates. Each crate's files
should be in that crate. A shared directory would also allow relative imports around the
library. Such an import gives a crate its own copy of a type, and Slint reports no error for it.

### Decision 3: Which files go into `koopagit-ui-common`?

- **Every file that more than one dialog file uses.** This means `theme`, `window`, `keys`,
  `common`, `dynmenu`, `splitter`, `diffpane`, `patchpane`, `remote_widgets` and `choose`, plus
  `NoticeBar` in a new `notice.slint`.
- **Only what the Log dialog needs.** `choose.slint` stays in `koopagit-ui`. It moves later,
  when a dialog that uses it leaves `koopagit-ui`.

**Recommended:** every file that more than one dialog file uses.
**Chosen:** every file that more than one dialog file uses.
**Why:** the later splits need these files in the common crate anyway. Moving them now means each
later item moves only dialog files. The extra widgets cost compile time only in crates that use
them, because each crate compiles the widgets it imports.

### Decision 4: How does `koopagit-dialogs` reach the three crates?

- **It depends on each crate and re-exports each.** `koopagit-ui` and `koopagit-ui-log` depend
  only on `koopagit-ui-common`, so cargo compiles them at the same time.
- **`koopagit-ui` re-exports the other two.** `koopagit-dialogs` keeps one dependency. But
  `koopagit-ui` must then wait for `koopagit-ui-log` before its own compile starts.

**Recommended:** it depends on each crate and re-exports each.
**Chosen:** it depends on each crate and re-exports each.
**Why:** the crates should compile in parallel. A dependency of `koopagit-ui` on the Log crate
would put two large compiles one after the other, and it would grow with every later split.

### Decision 5: How is the library named?

- **`koopagit_ui_common`** for the `links` key, the `as_library` name and the import
  (`"@koopagit_ui_common"`). It is the crate name with `_`.
- **A short name such as `koopaui`.** Shorter imports, but a second name for the same crate.

**Recommended:** `koopagit_ui_common`.
**Chosen:** `koopagit_ui_common`.
**Why:** a reader can find the crate from the import. The name cannot contain `-`, because the
compiler looks up `DEP_<NAME>` without replacing it.

### Decision 6: How is peak memory measured, and is the tool kept?

- **A committed `RUSTC_WRAPPER` script, `scripts/rustc-peak-rss.sh`.** It logs each compiler
  process's peak memory and time, and it also measures clippy. The later split items use it
  again.
- **A one-off measurement that is not committed.** Less to maintain, but each later item must
  build its own method, and the numbers are not comparable.

**Recommended:** a committed script.
**Chosen:** a committed script.
**Why:** each later split must show that its crates stay near 2 GB. That needs the same method
every time.

### Decision 7: Where are the findings recorded?

- **A new `docs/ui-crates.md`.** It holds how the crates fit together, how to measure, the
  numbers and the recommendation. The later items update it.
- **Only in the pull request text.** It is not kept in the tree, and later items cannot update it.

**Recommended:** a new `docs/ui-crates.md`.
**Chosen:** a new `docs/ui-crates.md`.
**Why:** the rule that a root file must import from the library is easy to miss. When it is
broken, Slint reports no error. The duplicate type shows up only later, as a compile error in
`koopagit-dialogs`. It belongs next to the code, and the later split items
need the numbers.
