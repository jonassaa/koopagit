# CI: clippy checks koopagit-ui once, not twice in parallel

Issue: #186

## Goal

`cargo clippy --workspace --all-targets` checks `koopagit-ui` in one compiler process, not two.
This holds wherever that command runs: CI (`ci.yml`, `macos-nightly.yml`), breeze's `verify`, and
a contributor's own machine. The workspace stays linted with `-D warnings` as before, and
`koopagit-ui`'s `src/lib.rs` is still linted, with the `debug-info` feature on.

## Why the second check happens

`--all-targets` means `--lib --bins --tests --benches --examples`. Cargo turns `--benches` into
"every target with `bench = true`", and a library has `bench = true` unless its manifest says
otherwise. In a check, a bench target is checked in test mode (`--test`). So `koopagit-ui`'s
library is checked twice: once as a library and once in test mode for benches. Its `[lib] test =
false` only removes the unit that `--tests` would add, and that unit was already gone.

This was measured on this tree on 2026-12-15 with
`cargo +nightly check --workspace --all-targets --locked --unit-graph -Z unstable-options`.
Today the unit graph holds two `koopagit_ui` check units, both with `debug-info`. With
`bench = false` added to `[lib]`, it holds one, still with `debug-info`. A small crate with
`[lib] test = false` shows the same: `cargo check --all-targets -v` runs `rustc` on the library
twice, the second time with `--test`, and once after `bench = false` is added.

## Changes

### `crates/koopagit-ui/Cargo.toml`

The `[lib]` table becomes:

```toml
# The crate has no tests or benchmarks, and its generated code is about 60 MB.
# Skip every extra compile as a test or bench harness. `bench = false` matters
# for `cargo clippy --all-targets`: without it, `--benches` checks the library
# a second time in test mode, in parallel with the first, and each check takes
# over 7 GB of memory.
[lib]
test = false
doctest = false
bench = false
```

Nothing else in the file changes.

### Left alone

- The clippy commands in `.github/workflows/ci.yml` (the `check` and `macos` jobs),
  `.github/workflows/macos-nightly.yml`, `breeze.yml`'s `verify`, `CLAUDE.md`,
  `CONTRIBUTING.md`, `README.md` and `.github/pull_request_template.md`. They keep
  `--workspace --all-targets` and get the single check from the manifest (Decision 1).
- `CHANGELOG.md`: users see no change.
- `docs/divergences.md`: this is not a difference from TortoiseGit.
- Splitting `koopagit-ui` to lower the 9.1 GB of a full build. The issue names that a separate item.

## Verification

- The contract's `verify` command passes.
- **One check unit, from the unit graph.** Run
  `cargo +nightly check --workspace --all-targets --locked --unit-graph -Z unstable-options` and
  count the units whose target name is `koopagit_ui` and whose target kind is not
  `custom-build`. There is exactly one, and its features are `["debug-info"]`. Before the change
  there are two.
- **One check unit, from clippy itself.** Run
  `cargo clean -p koopagit-ui && cargo clippy --workspace --all-targets --locked -v -- -D warnings`
  and count the `Running` lines that hold `--crate-name koopagit_ui`. There is exactly one, it
  has `--crate-type lib` and no `--test`, and it has `--cfg 'feature="debug-info"'`.
- `cargo test --workspace --locked` runs the same tests as before. `koopagit-ui` adds no test
  binary, as before.

## To-dos

None.

## Decisions

### Decision 1: How does clippy come to check `koopagit-ui` once?

- **Add `bench = false` to `koopagit-ui`'s `[lib]`.** One line in one manifest. Every
  `--all-targets` run gets the single check, in CI, in `verify` and on a contributor's machine.
  No command changes.
- **Split the clippy command in two.** `--exclude koopagit-ui` for the workspace, then
  `-p koopagit-ui --lib --features debug-info`. This must change in two workflow files,
  `breeze.yml` and the docs, and a person must push the workflow changes. A contributor who runs
  the old command still gets two checks in parallel.

**Recommended:** add `bench = false`.
**Chosen:** add `bench = false`.
**Why:** the second check comes from the bench rule, so turning that rule off removes the cause in
one place. The split command treats the symptom in six places. A contributor who runs the plain
`--all-targets` command would still check the crate twice.

### Decision 2: Does a check guard against the second unit coming back?

- **No extra check.** The manifest comment says why `bench = false` is there.
- **A CI step that counts the `koopagit_ui` units.** It needs nightly cargo for `--unit-graph`, or
  parsing `-v` output, and a change to a workflow file.

**Recommended:** no extra check.
**Chosen:** no extra check.
**Why:** only an edit to `koopagit-ui`'s `[lib]` table can bring the second unit back, and the
comment sits on that table. A CI step would add a nightly toolchain and a workflow change for a
one-line setting.
