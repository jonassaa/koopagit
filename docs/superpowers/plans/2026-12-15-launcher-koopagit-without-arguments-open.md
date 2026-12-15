# Plan: `koopagit` without arguments opens the Log

## Goal

Running the launcher with no arguments inside a repository opens the Log, as `koopagit log` does.

## Spec

`docs/superpowers/specs/2026-12-15-launcher-koopagit-without-arguments-open-design.md`, sections "Behaviour", "Design", "Docs" and "Tests".

## Drift

None. The tree matches the spec's account of `main` and `cli::command`.

## Global constraints

- Only an empty argument list changes. `koopagit --wait`, `/command:` lines, help and version stay as they are.
- The repository rule is `Repo::discover_including_bare`, the same as `koopagit log`.
- The check runs in the parent process, before detaching, and only when the list is empty.
- Outside a repository, clap prints the usage and the launcher exits with status 2.
- The new help paragraph reads: `Run 'koopagit' without arguments inside a repository to open its log.` It sits before the line about `koopagit help <command>`.
- No change in `koopagit-core`, `koopagit-dialogs` or the shell extensions.

## File list

- `crates/koopagit-proc/src/main.rs`: `effective_args`, its call at the start of `main`, and its tests.
- `crates/koopagit-proc/src/cli.rs`: the new help paragraph and tests for it and for `parse(["log"])`.
- `docs/divergences.md`: the "Subcommand syntax" row.
- `README.md`: the first line of the example block in "Using KoopaGit".

## Tasks

### Task 1: The bare command opens the Log

Deliverable: an empty command line inside a repository runs as `log`, the help text explains it, and the docs record the divergence.
Spec sections: Behaviour 1 to 4, Design, Docs, Tests.
Files: the four files above.
Produces `effective_args`, which takes the argument list and a closure that says whether the current folder is in a repository, and returns the arguments to run with.
Tests come first: the `effective_args` cases, the `parse(["log"])` case and the help text case.
