# Plan: UI split 4/4, the `koopagit-ui-extras` crate and what stays in `koopagit-ui`

## Goal

Move the Export, Format Patch, Repository Browser, SVN, Send Mail, Commit Is On Refs, First Start and About dialogs into a new `koopagit-ui-extras` crate, and rewrite `docs/ui-crates.md` for the finished set of ten UI crates with final measurements.

## Spec

`docs/superpowers/specs/2026-12-16-ui-split-4-4-koopagit-ui-extras-crate-an-design.md`. The plan cites its sections ("Changes", "How the build measures", "Verification", "Decisions") and does not restate them.

## Drift

None found. Parts 1 to 3 are merged: nine UI crates exist, `koopagit-ui-remote` is the template, `koopagit-ui`'s `dialogs.slint` has the three export lines the spec names, and `docs/ui-crates.md` describes nine UI crates. The build machine is the Mac (Apple M4 Pro, macOS 27.2.1, rustc 1.99.0), so `cupertino` is the normal style here and the spec's step 1 needs no edit of `build.rs` for the main measurements. Only the `fluent` style run of step 7 edits `build.rs`.

## Global constraints

- The three moved `.slint` files move with `git mv` and keep their content byte for byte.
- No `links` key in the new `Cargo.toml`. `[lib]` has `test = false`, `doctest = false`, `bench = false`.
- Feature `debug-info = ["koopagit-ui-common/debug-info"]`. Slint and slint-build stay at `1.18`.
- Both root files `ui/dialogs.slint` import all 9 globals and all 10 structs from `"@koopagit_ui_common"`.
- Style is `cupertino` on macOS and `fluent` elsewhere. Measurements use `cupertino` and `-j3`. Forced style edits to `build.rs` are never committed.
- Left alone: workflows, `breeze.yml`, `CONTRIBUTING.md`, `CLAUDE.md`, `CHANGELOG.md`, `docs/divergences.md`, `scripts/`, old specs and plans.
- The Slint tests in `koopagit-dialogs/tests` must keep passing.
- Docs numbers are measured on this machine, with no gaps and no invented values.
- Decision 8: a crate over the aim is recorded, not regrouped.
- Every task ends with `cargo fmt --all --check`, clippy with `-D warnings` and the workspace tests passing.

## File list

- `crates/koopagit-ui-extras/{Cargo.toml,build.rs,src/lib.rs,ui/dialogs.slint}`: new crate root, copied from `koopagit-ui-remote`.
- `crates/koopagit-ui-extras/ui/{extras,export,repobrowser}.slint`: moved from `koopagit-ui`.
- `crates/koopagit-ui/ui/dialogs.slint`: loses the three export lines.
- `crates/koopagit-ui/Cargo.toml` and `src/lib.rs`: new description and doc comment.
- `crates/koopagit-dialogs/Cargo.toml` and `src/lib.rs`: depend on and re-export the new crate.
- `Cargo.toml` and `Cargo.lock`: workspace dependency, `debug = false` profile, lock entry.
- `docs/architecture.md`: crate list.
- `docs/ui-crates.md`: rewritten as the spec's "docs/ui-crates.md" section lists.

## Tasks

### Task 1: the `koopagit-ui-extras` crate

Deliverable: `koopagit-ui-extras` exists, `koopagit-ui` no longer compiles the three files, and `koopagit-dialogs` re-exports the new crate, so every dialog works as before.
Spec sections: "New crate koopagit-ui-extras", "koopagit-ui", "koopagit-dialogs", "Workspace", and the Verification checks for one type per shared struct, `debug = false`, `debug-info` and the test harness.
Files: all code and manifest files in the file list, and `docs/architecture.md`.
Test first: before the change, `use koopagit_ui_extras` fails. The build adds the crate, then runs the workspace tests (the Slint UI tests in `koopagit-dialogs/tests` open the moved dialogs), and checks the generated `dialogs.rs` files and the `-v` compile lines.
Produces: the crate `koopagit-ui-extras` with library name `koopagit_ui_extras`, for Task 2.

### Task 2: measurements and documentation

Deliverable: `docs/ui-crates.md` describes ten UI crates with final measured numbers, on the branch and on the base `7c96165`.
Spec sections: "docs/ui-crates.md", "How the build measures", and the last Verification bullet.
Files: `docs/ui-crates.md`.
Run the measurements in the foreground, steps 2 to 7 of "How the build measures": the test build, clippy, the release build, the generated sizes, the whole build's peak by a sampling loop that is not committed, and the style builds. Then run the same on a worktree of the base. Check section 5's claims again with `-v` builds. Then write the document. The window check of the Verification is attempted, and the outcome says so when the machine cannot show a window.
Produces: nothing for later tasks.

## Spec walk

Changes: Task 1 for code and `architecture.md`, Task 2 for `ui-crates.md`. How the build measures: Task 2. Verification: both. To-dos: none. Decisions: applied in Task 1 (1, 2, 3) and Task 2 (4 to 8).
