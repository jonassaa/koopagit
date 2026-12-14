# Plan: repository URLs back to jonassaa/koopagit

## Goal

Every live link to the repository names `jonassaa/koopagit` again.

## Spec

`docs/superpowers/specs/2026-12-14-update-repository-urls-after-move-from-c-design.md`, section "Changes".

## Drift

None. The tree matches the spec's file list.

## Global constraints

- Replace only the owner `ClaveConsulting` with `jonassaa`. Keep scheme, host, path, `.git` and `main`.
- Leave everything under `docs/superpowers/` and `.github/workflows/` alone.
- No CHANGELOG entry and no new test.

## File list

- `Cargo.toml`, `CHANGELOG.md`, `README.md`, `SECURITY.md`, `install.sh`, `install.ps1`: owner in URLs.
- `.github/ISSUE_TEMPLATE/config.yml`, `parity.yml`: owner in URLs.
- `crates/koopagit-proc/src/update.rs`: three constants and the two tests that pin them.
- `scripts/testdata/CHANGELOG.md`: fixture link lines.

## Tasks

### Task 1: Replace the owner in every live URL

Deliverable: the grep in the spec's "Done when" prints nothing, and verify passes.
Spec sections: Changes, Done when. Files: the list above. Produces no interfaces.
The existing `update.rs` tests are edited with the constants, so they stay green.

## To-do

Check private vulnerability reporting on `jonassaa/koopagit` after merge (spec To-dos).
