# CLAUDE.md: document that work runs through breeze

Issue: #172

## Goal

`CLAUDE.md` tells an agent that KoopaGit's work runs through breeze. It says what a breeze item
is, that `breeze.yml` is the contract, and that new work is filed as a breeze item instead of
being started ad hoc. No live document keeps the old "autopilot" name.

## What the tree shows

- `breeze.yml` sits at the repo root. Commit 30fa35b renamed it from `autopilot.yml` and kept
  its contents. It names `setup` (`cargo fetch --locked`), `verify`, the CI workflow (`CI`) and
  the spec and plan paths (`docs/superpowers/specs`, `docs/superpowers/plans`).
- `CLAUDE.md` has no section about breeze, and no mention of autopilot.
- `git grep -i autopilot` finds the old name only in specs and plans under
  `docs/superpowers/`. Those are history and stay as they are. `README.md`, `CONTRIBUTING.md`,
  `CHANGELOG.md`, `docs/architecture.md`, `docs/divergences.md`, `docs/spec/`, `docs/plans/`,
  `.github/` and `.gitignore` do not mention it. So the rename needs no change today; the build
  runs the same search again and replaces any live mention it finds.

## Change

Only `CLAUDE.md`. A new section goes between `## Settled decisions` and `## Git history`, with
this text:

```markdown
## Work runs through breeze

KoopaGit's work runs through breeze. Each piece of work is a breeze item: a GitHub issue with the
`breeze` label. Breeze carries an item from its spec, through the build, to a merged pull request.

- `breeze.yml` at the repo root is the contract: the `setup` and `verify` commands, the CI
  workflow, and where specs and plans go (`docs/superpowers/specs`, `docs/superpowers/plans`).
- File new work as a breeze item. Don't start it ad hoc.
- Specs and plans under `docs/superpowers/` are history. Don't rewrite them for later changes,
  such as the rename from "autopilot" to breeze.
```

The section follows the file's style: a short paragraph, then bullets. It does not repeat the
values in `breeze.yml`, so it stays true when the contract changes.

## Verification

- `git grep -n -i autopilot -- ':!docs/superpowers'` prints nothing.
- The repo's `verify` command passes:
  `cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked`.
  The change touches no code, so this only confirms nothing else broke.

## Out of scope

- `CONTRIBUTING.md`. It is for people, and the issue asks only for `CLAUDE.md`.
- The `## Verification` section of `CLAUDE.md`. The issue settles that it already matches
  `breeze.yml`'s `verify` command.
- Old branch names (`autopilot/<n>-...`) and the specs and plans under `docs/superpowers/`.

## To-dos

None.

## Decisions

### Decision 1: Where in `CLAUDE.md` does the section go?

- **Between `## Settled decisions` and `## Git history`.** The product and architecture rules
  come first. The way work is done (breeze, then the git history and verification rules) follows
  in one block.
- **At the end, after `## Verification`.** Easy to find, but it separates breeze from the git
  history rules that apply to breeze's merges.

**Recommended:** between `## Settled decisions` and `## Git history`.
**Chosen:** between `## Settled decisions` and `## Git history`.
**Why:** it keeps the three rules about how work is done together, and breeze comes first because
the other two apply to what it produces.

### Decision 2: Does the section copy the values from `breeze.yml`?

- **Name the parts, not the values.** The section says `breeze.yml` holds setup, verify, the CI
  workflow and the spec and plan paths. Only the paths are named, because agents look for them.
- **Copy each value.** An agent sees the commands without opening the file, but the copy goes
  stale when `breeze.yml` changes.

**Recommended:** name the parts, not the values.
**Chosen:** name the parts, not the values.
**Why:** `breeze.yml` stays the one source, and the section stays brief, as the issue asks.

### Decision 3: Does the section say the historical docs keep the old name?

- **Yes, in one bullet.** An agent that finds "autopilot" in an old spec knows to leave it.
- **No.** Shorter, but an agent may "fix" history in a later item.

**Recommended:** yes, in one bullet.
**Chosen:** yes, in one bullet.
**Why:** the issue says these docs stay as they are, and one line stops a later session from
changing them.
