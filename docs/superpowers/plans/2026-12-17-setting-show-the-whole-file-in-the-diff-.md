# Plan: setting for the whole-file diff view (#205)

## Goal

A "Collapse unchanged lines" setting decides whether each file opened in the built-in diff pane starts folded or whole.

## Spec

`docs/superpowers/specs/2026-12-17-setting-show-the-whole-file-in-the-diff--design.md`. Sections 1 to 5 and Design are built as written.

## Drift

None found. The tree matches the spec's "What is there today".

## Global constraints

- Key: `TortoiseGitMerge\Collapsed`, stored `1` (folded, default) or `0` (whole file). Read with `Settings::bool(key, true)`.
- Label: "Collapse unchanged lines", in a new group "View" after "Tab size:" in Diff viewer.
- The explanation stays under 200 characters.
- A window reads the setting once, when it opens. The ≡ button never writes the setting.
- `replace` keeps `whole-file`. `fold` in koopagit-core does not change.
- Every change ends with `cargo fmt --check`, clippy with `-D warnings`, and `cargo test`.

## File list

- `crates/koopagit-ui-common/ui/diffpane.slint`: new `in property <bool> start-whole-file` on `DiffPane`.
- `crates/koopagit-dialogs/src/diffpane.rs`: `COLLAPSED`, `whole_file_setting`, `apply_font` sets both properties, `set` copies `start-whole-file` into `whole-file`.
- `crates/koopagit-dialogs/tests/diffpane.rs`: pane tests for the new start behaviour.
- `crates/koopagit-dialogs/src/settings/pages.rs`: the "View" group and checkbox, plus its tests.
- `crates/koopagit-dialogs/src/settings/search.rs`: a search test.
- `docs/divergences.md`: the "Folding, overview ruler and current block" and "Diff font" rows.

## Tasks

### Task 1: the pane starts each file as the setting says

Deliverable: a pane given settings with `Collapsed=0` opens every new file whole, and one given none still folds. A press of ≡ no longer carries to the next file. Implements Behaviour 2 to 5 and the Design for `diffpane.slint` and `diffpane.rs`.
Files: `diffpane.slint`, `diffpane.rs`, `tests/diffpane.rs`.
Produces: `diffpane::COLLAPSED` (the key), `diffpane::whole_file_setting(&Settings) -> bool` (true means whole file), and the `start-whole-file` property.

### Task 2: the option in Settings, the search and the docs

Deliverable: the checkbox appears in Diff viewer, is saved and found by the search, and the divergences rows describe it. Implements Behaviour 1, the `pages.rs` Design and Docs.
Files: `pages.rs`, `search.rs`, `docs/divergences.md`.
Produces: the setting a user can change.
