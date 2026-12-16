# Plan: UI split 3/4, the `koopagit-ui-diff` and `koopagit-ui-remote` crates

## Goal

Move the File Diff dialog and the viewers, and the Sync, Push, Pull/Fetch and Clone dialogs, into two new UI crates that follow `koopagit-ui-files`, and record the measured size and peak memory in `docs/ui-crates.md`.

## Spec

`docs/superpowers/specs/2026-12-16-ui-split-3-4-koopagit-ui-diff-and-koopag-design.md`. The plan cites its sections ("Changes", "How the build measures", "Verification") and does not restate them.

## Drift

None found. Parts 1 and 2 are merged: seven UI crates exist, `koopagit-ui-files` is the template, `koopagit-ui`'s `dialogs.slint` has the six export lines the spec names, and `docs/ui-crates.md` describes seven UI crates.

## Global constraints

- The six moved `.slint` files move with `git mv` and keep their content byte for byte.
- No `links` key in the new `Cargo.toml` files. `[lib]` has `test = false`, `doctest = false`, `bench = false`.
- Feature `debug-info = ["koopagit-ui-common/debug-info"]`. Slint and slint-build stay at `1.18`.
- Each new root file `ui/dialogs.slint` imports all 9 globals and all 10 structs from `"@koopagit_ui_common"`.
- Style is `cupertino` on macOS and `fluent` elsewhere. Measurements use `cupertino` and `-j3`. Forced `cupertino` edits to `build.rs` are never committed.
- Left alone: workflows, `breeze.yml`, `CONTRIBUTING.md`, `CLAUDE.md`, `CHANGELOG.md`, `docs/divergences.md`, old specs and plans.
- The Slint tests in `koopagit-dialogs/tests` must keep passing.
- Docs numbers are measured on this machine, with no gaps and no invented values.
- Decision 6: a crate over the aim is recorded, not regrouped.

## File list

- `crates/koopagit-ui-diff/{Cargo.toml,build.rs,src/lib.rs,ui/dialogs.slint}`: new crate root, copied from `koopagit-ui-files`.
- `crates/koopagit-ui-diff/ui/{filediff,viewers}.slint`: moved from `koopagit-ui`.
- `crates/koopagit-ui-remote/{Cargo.toml,build.rs,src/lib.rs,ui/dialogs.slint}`: new crate root.
- `crates/koopagit-ui-remote/ui/{sync,push,pullfetch,clone}.slint`: moved from `koopagit-ui`.
- `crates/koopagit-ui/ui/dialogs.slint`: loses the six export lines.
- `crates/koopagit-ui/Cargo.toml`: new `description`.
- `crates/koopagit-dialogs/Cargo.toml` and `src/lib.rs`: depend on and re-export both new crates.
- `Cargo.toml` and `Cargo.lock`: workspace dependencies, `debug = false` profiles, lock entries.
- `docs/architecture.md`: crate list.
- `docs/ui-crates.md`: opening table, sections 1 to 6 as the spec lists.

## Tasks

### Task 1: the two new UI crates

Deliverable: `koopagit-ui-diff` and `koopagit-ui-remote` exist, `koopagit-ui` no longer compiles the six files, and `koopagit-dialogs` re-exports both, so every dialog works as before.
Spec sections: "New crate koopagit-ui-diff", "New crate koopagit-ui-remote", "koopagit-ui", "koopagit-dialogs", "Workspace", and the Verification checks for one type per shared struct, `debug = false`, `debug-info` and the test harness.
Files: all code and manifest files in the file list above.
Test first: the spec's checks are the failing tests. Before the change, a `use koopagit_ui_diff` fails. The build adds the crates, then runs the workspace tests (the Slint UI tests in `koopagit-dialogs/tests` cover the dialogs), and checks the generated files and the `-v` compile lines.
Produces: crate names `koopagit-ui-diff` and `koopagit-ui-remote`, library names `koopagit_ui_diff` and `koopagit_ui_remote`, for Task 2.

### Task 2: measurements and documentation

Deliverable: `docs/ui-crates.md` and `docs/architecture.md` describe nine UI crates, with measured numbers.
Spec sections: "docs/architecture.md", "docs/ui-crates.md", "How the build measures", and the last Verification bullet.
Files: `docs/architecture.md`, `docs/ui-crates.md`.
Run the measurements in the foreground: the clean test build, the clippy build, the generated sizes, the base commit on a Linux machine, and the style builds with `cupertino` and `fluent` (edits reverted). Section 5's claims are checked again with `-v` builds. Then write sections 1 to 6. The window check of the spec's Verification is attempted, and the outcome says so when the machine cannot show a window.
Produces: nothing for later tasks.

## Spec walk

Changes: Task 1 for code, Task 2 for docs. How the build measures: Task 2. Verification: both. To-dos: none. Decisions: applied in Task 1 (1, 2) and Task 2 (3, 4, 5, 6).
