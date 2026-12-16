# Plan: split koopagit-ui into several Slint crates

**Goal:** move the shared Slint files into `koopagit-ui-common` and the Log dialog into
`koopagit-ui-log`, sharing every struct and global as one Rust type through Slint's library
mode, and record the measured compile memory and a split recommendation in `docs/ui-crates.md`.

**Spec:** `docs/superpowers/specs/2026-12-15-prototype-split-koopagit-ui-into-several-design.md`

## Drift

- `welcome.slint` refers to two images, not one: `images/koopagit.png` and
  `images/folder-plus.svg`. Both get the cross-crate path into `koopagit-ui-common/ui/images/`.
- `welcome.slint` also imports the Cascadia Code font, like `commit.slint`. Both keep their own
  font import, pointed at `../../koopagit-ui-common/ui/fonts/` (spec, "crates/koopagit-ui").
- `assets/logo/render.sh` names `crates/koopagit-dialogs/ui/images/`, a path that was already
  stale before this item. The spec does not list it, so it stays as it is.
- The spec's measurement commands give `RUSTC_WRAPPER=scripts/rustc-peak-rss.sh`. Cargo runs the
  wrapper from each package's directory, so the build uses the absolute path (`$PWD/scripts/…`).
  `docs/ui-crates.md` shows the absolute form.

## Global constraints

- The library name is `koopagit_ui_common` for the `links` key, `as_library` and every
  `"@koopagit_ui_common"` import (Decision 5).
- Moved files move with `git mv` so their history follows them.
- Each UI crate: `[lib] test = false`, `doctest = false`, `bench = false`; feature `debug-info`;
  `[profile.dev.package.<name>] debug = false` in the workspace manifest.
- `koopagit-ui-log`'s and `koopagit-ui`'s `debug-info` turn on `koopagit-ui-common/debug-info`.
- The root `.slint` file of each dependent crate imports every shared global and struct it uses
  from `"@koopagit_ui_common"`. No file outside `koopagit-ui-common` imports a shared file by a
  relative path (Decision 2).
- Slint stays `1.18` in manifests and `1.18.1` in `Cargo.lock`. No new external package.
- Not touched: `.github/workflows/*`, `breeze.yml`, `CONTRIBUTING.md`, `CLAUDE.md`,
  `CHANGELOG.md`, `docs/divergences.md`.
- Measurements: macOS, `cupertino` style, `-j3`, clean target directory (spec, "How the build
  measures").
- If library mode cannot give one shared Rust type, commit no split; write `docs/ui-crates.md`
  with the failure and the base numbers, and end with the question the spec names.

## File list

- `scripts/rustc-peak-rss.sh` (new): the `RUSTC_WRAPPER` that logs peak memory and time.
- `crates/koopagit-ui-common/Cargo.toml`, `build.rs`, `src/lib.rs` (new): the library crate.
- `crates/koopagit-ui-common/ui/lib.slint` (new): the library's entry file and its exports.
- `crates/koopagit-ui-common/ui/notice.slint` (new): `NoticeBar`, moved out of `msgbox.slint`.
- `crates/koopagit-ui-common/ui/{theme,window,keys,common,dynmenu,splitter,diffpane,patchpane,remote_widgets,choose}.slint`,
  `fonts/`, `images/` (moved): the shared Slint files and assets.
- `crates/koopagit-ui-log/Cargo.toml`, `build.rs`, `src/lib.rs` (new): the Log crate.
- `crates/koopagit-ui-log/ui/log.slint` (moved): the Log, Statistics and Notes dialogs.
- `crates/koopagit-ui/Cargo.toml`, `build.rs`: depend on the library, library-mode build.
- `crates/koopagit-ui/ui/dialogs.slint`: drops the moved exports, imports from the library.
- `crates/koopagit-ui/ui/*.slint` (the importers): import from `"@koopagit_ui_common"`.
- `crates/koopagit-ui/ui/msgbox.slint`: keeps `MessageBox`, imports `NoticeBar` from the library.
- `crates/koopagit-dialogs/Cargo.toml`: depends on all three UI crates; `debug-info` in tests.
- `crates/koopagit-dialogs/src/lib.rs`: re-exports all three crates.
- `crates/koopagit-dialogs/src/menus/mod.rs`: the generated `dynmenu.slint` path and messages.
- `crates/koopagit-dialogs/tests/diffpane.rs`: the `Splitter` import path.
- `Cargo.toml`, `Cargo.lock`: workspace dependencies and dev-profile entries for the new crates.
- `README.md`, `.gitattributes`, `docs/architecture.md`: paths and the crate list.
- `docs/ui-crates.md` (new): how the crates fit, how to measure, numbers, recommendation.

## Tasks

### Task 1: the memory measuring script

Deliverable: `scripts/rustc-peak-rss.sh`, which logs one line per compiler call (crate name,
test or lib, peak MB, seconds) to `KOOPAGIT_RSS_LOG` and passes stdout, stderr and the exit
code through unchanged. Spec: "New script `scripts/rustc-peak-rss.sh`", "How the build
measures" step 1. Files: the script. The base commit's two runs (`cargo test --no-run` and
`cargo clippy`) are taken with it before any other change; their logs are kept outside git for
task 3. Test: a smoke run with a fake command that writes to stdout and stderr and exits 3, which
must show both streams, exit 3 and log one line; a run without `KOOPAGIT_RSS_LOG` logs nothing.
Produces: the log format `<crate>\t<test|lib>\t<MB>\t<s>`, which task 3 reads.

### Task 2: the common crate, the Log crate and the rewired dialogs

Deliverable: `koopagit-ui-common` built as the `koopagit_ui_common` library,
`koopagit-ui-log` holding `log.slint`, `koopagit-ui` holding the rest, and `koopagit-dialogs`
using all three with no type conversions. Spec: "Changes" (every subsection except the script
and the document), Decisions 1 to 5. Files: everything in the file list except the script and
`docs/ui-crates.md`. These changes are one task because the tree does not compile in between.
Test first: a new test in `koopagit-dialogs/tests` that installs `FileListMenu` on both a
`LogDialog` and a `CommitDialog` through the same `&FileListBridge` type, and fails to compile
while the Log crate does not exist. Then the whole `verify`. Then the checks in the spec's
Verification section: the generated files of `koopagit-ui` and `koopagit-ui-log` contain no
definition of `FileRow`, `FileListBridge`, `Theme` or `DiffPane`; `cargo build -v` shows no
`-C debuginfo` above 0 for the three UI crates; `cargo test -p koopagit-dialogs --no-run -v`
shows `feature="debug-info"` for all three; no UI crate is compiled with `--test`, and clippy
compiles each once. Produces: the crate names and library name that task 3 documents.

### Task 3: the measurements and the recommendation

Deliverable: `docs/ui-crates.md` with the six sections the spec lists, filled with measured
numbers. Spec: "New document `docs/ui-crates.md`", "How the build measures" steps 2 to 4.
Files: `docs/ui-crates.md`. Work: the two measured runs after the split from a clean target
directory (the three UI crates cleaned with `cargo clean -p` before clippy); each UI crate's
generated `.rs` size with `cupertino`, and with `fluent` from an uncommitted `build.rs` change;
the recommendation computed from the issue's per-dialog sizes and the measured MB of memory per
MB of generated code. Check: every section present, no empty table cell; the Log and Commit
windows open with `cargo run -p koopagit-proc` and look as on the base commit.

## Spec coverage

- "How Slint 1.18 shares types between crates": task 2 builds on it, task 3 records it.
- "Changes", all crate and workspace subsections: task 2. "New script": task 1.
  "New document": task 3.
- "How the build measures": task 1 (base) and task 3 (after, generated size, fluent).
- "When library mode does not work": task 2 stops there if it must; task 3 then writes the
  failure document.
- "Left alone": the global constraints.
- "Verification": task 2 (verify, one type, debug flags, harness) and task 3 (the windows, the
  document).
