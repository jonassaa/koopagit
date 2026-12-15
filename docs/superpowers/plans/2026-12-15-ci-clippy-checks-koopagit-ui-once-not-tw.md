# Plan: clippy checks koopagit-ui once

**Goal:** `cargo clippy --workspace --all-targets` checks `koopagit-ui` in one compiler process.

**Spec:** `docs/superpowers/specs/2026-12-15-ci-clippy-checks-koopagit-ui-once-not-tw-design.md`

**Drift:** none.

**Global constraints:** only `crates/koopagit-ui/Cargo.toml` changes; no workflow, docs or changelog edits.

## File list

- `crates/koopagit-ui/Cargo.toml`: add `bench = false` to `[lib]` and update its comment.

## Tasks

### Task 1: One clippy check for koopagit-ui

Deliverable: the `[lib]` table has `bench = false`, so clippy runs `rustc` once for `koopagit_ui`. Implements the spec's Changes and Verification sections. The "test" is the clippy `-v` count of `--crate-name koopagit_ui` runs, before and after.
