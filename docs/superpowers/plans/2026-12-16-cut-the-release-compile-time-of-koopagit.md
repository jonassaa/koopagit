# Plan: record the release build's time and memory (#196)

## Goal

Add section 8, "The release profile", to `docs/ui-crates.md`, with the unchanged release build measured
again on this machine, and change no build setting.

## Spec

`docs/superpowers/specs/2026-12-16-cut-the-release-compile-time-of-koopagit-design.md`. The plan cites its
sections: "What the measurements show", "Changes", "How the build measures", "Verification" and
Decisions 1 to 7.

## Drift

- The spec's tables come from Ubuntu on WSL2 with the `fluent` style. This build runs on an Apple
  M4 Pro Mac (14 cores, 48 GB, macOS), rustc 1.99.0, where the build scripts choose `cupertino`. The
  spec says to measure on the machine the build runs on, so the "Before and after" table holds this
  Mac's numbers. The spec's two settings tables stay as the record of the WSL2 runs, and section 8
  names the machine and style of each.
- The tree is commit `459bc45` plus only the spec and this plan, as the spec expects. No other drift.

## Global constraints

- No profile change. The workspace `Cargo.toml`, every crate's `Cargo.toml` and `Cargo.lock` stay as they are.
- Only `docs/ui-crates.md` and files under `docs/superpowers/` change. No `build.rs` is edited for the measurement.
- Section 8 sits after section 7. Sections 1 to 7 stay as they are, except one added paragraph in section 2.
- The measured commands use `-j3`, `--locked`, a clean target directory and `scripts/rustc-peak-rss.sh`.
- Date in section 8 is 2026-12-16. The spec's own numbers keep their machine, commit `459bc45` and command.
- Every table cell holds a measured number. Writing: short sentences, the same word for the same thing.
- No `CHANGELOG.md` or `docs/divergences.md` entry.

## File list

- `docs/ui-crates.md`: gains section 8 and one paragraph in section 2. This is the only product change.
- `docs/superpowers/plans/2026-12-16-cut-the-release-compile-time-of-koopagit.md`: this plan.

## Tasks

### Task 1: the measured release profile record

Deliverable: the release build measured twice on this Mac, and `docs/ui-crates.md` holding section 8 and the
section 2 paragraph. Implements "How the build measures", "Changes" and "Verification".

Steps: run `cargo clean`, then the spec's release command with the wrapper and `--timings`, twice. During
the second run, a loop outside the repository sums the resident memory of every process under `cargo`.
Read each UI crate's and `koopagit-dialogs`' peak and time from the wrapper's log, and the start of
`koopagit-dialogs`, the end of the last UI crate and the end of the build from the `--timings` report.
Then write the section: what made the build slow, where the memory goes, the settings tried (both
tables from the spec, with the WSL2 machine, date, commit and command, and the sentence that those runs
rebuild only the KoopaGit crates), what was changed (nothing, with the reason per setting), the
before and after table of this Mac's two runs, and what would lower memory. Check the claims the
spec's text makes against this Mac's numbers and say where a number differs.

Test: the failing check is that `docs/ui-crates.md` has no section 8 and `git diff main --stat` names more than
docs. The passing check is a section 8 with a number in every cell, the diff naming only documents, and the
contract's `verify` passing.

Produces: nothing for later tasks. It is the only task.
