# Plan: CLAUDE.md documents that work runs through breeze

**Goal:** `CLAUDE.md` says that work runs through breeze.

**Spec:** `docs/superpowers/specs/2026-12-14-claude-md-document-that-work-runs-throug-design.md`

## Drift

None. `git grep -i autopilot` outside `docs/superpowers` finds nothing, as the spec says.

## Global constraints

- Only `CLAUDE.md` changes. Specs and plans under `docs/superpowers/` stay as they are.
- The section does not copy values from `breeze.yml`.

## File list

- `CLAUDE.md`: new section "Work runs through breeze" between "Settled decisions" and "Git history".

## Tasks

### Task 1: the CLAUDE.md section

Deliverable: the section with the spec's exact text. Implements the spec's Change section.
Files: `CLAUDE.md`. Produces no interfaces. There is no test to write, because the change is
documentation. The check is the grep and `verify` from the spec's Verification section.
