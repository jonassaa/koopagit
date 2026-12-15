# Log window: Fetch, Pull and Push buttons: task plan

## Goal

Add `Fetch...`, `Pull...` and `Push...` buttons to the Log window's Jump row. Each opens its launcher
dialog for the Log's repository, and the Log reloads when that process exits.

## Spec

`docs/superpowers/specs/2026-12-15-log-window-fetch-pull-and-push-buttons-design.md`

## Drift

- `log::open_for_test`, `open_for_test_with` and `open_for_test_finish` find the repository with
  `Repo::discover`, which fails for a bare repository. The spec's bare-repository live test needs a
  Log opened on a bare repository. The three helpers will use `Repo::discover_including_bare`, as the
  launcher does (`crates/koopagit-proc/src/main.rs`). It tries `discover` first, so a normal
  repository behaves as before.

- The spec says the Jump row has room for the buttons. Measured, the row needs 685 px with them, more
  than the window's `min-width` of 680 px. The `Jump:` text box goes from 180 px to 140 px and the jump
  type box from 170 px to 150 px, so the row needs 625 px.

## Global constraints

- Button labels, in this order: `Fetch...`, `Pull...`, `Push...`. No access-key `&`.
- Invocations: `/command:fetch /path:<workdir>`, `/command:pull /path:<workdir>` (the existing
  `pull_invocation`), `/command:push /path:<workdir>`. No other key.
- `<workdir>` is the Log's repository root.
- Every click goes through `spawn_launcher_then`. The `done` callback upgrades a weak handle and
  invokes refresh. A closed Log does nothing.
- `Pull...` is disabled when the repository is bare. `Fetch...` and `Push...` stay enabled.
- The bottom bar and the window's `min-width` (680 px) do not change.
- Record the addition in `docs/divergences.md`, in the "Log, RefLog, Browse References, Reset" table.
- Do not edit the spec.

## File list

- `crates/koopagit-ui/ui/log.slint`: narrower Jump text and type boxes, three buttons at the right end of the Jump row, three callbacks
  (`fetch-clicked`, `pull-clicked`, `push-clicked`), and `in property <bool> pull-enabled` (default `true`).
- `crates/koopagit-dialogs/src/logactions.rs`: public `fetch_invocation` and `push_invocation` beside
  `pull_invocation`, with a unit test for the three invocations.
- `crates/koopagit-dialogs/src/log.rs`: set `pull-enabled` from `bare`, bind the three callbacks, and make
  the test openers find bare repositories.
- `crates/koopagit-dialogs/tests/log_sync_buttons_live.rs`: live test that `pull-enabled` follows the
  repository (one test per binary, as the other live Log tests do).
- `docs/divergences.md`: one new row.

## Tasks

### Task 1: the Fetch, Pull and Push buttons

Deliverable: the three buttons open their dialogs through `spawn_launcher_then`, the Log reloads when
each process ends, and `Pull...` is disabled in a bare repository.

Spec sections: Behaviour 1 to 7, Changes, Testing, Decisions 1 to 5.

Files: all files in the file list.

Test first: the unit test for the three invocations (fails because `fetch_invocation` and
`push_invocation` do not exist), and the live test for `pull-enabled` on a normal and a bare repository
(fails because the property does not exist). The refresh on exit is covered by reading the code against
`workingtree.rs`, which uses the same helper, and by a test of the `done` closure's behaviour through
`invoke_refresh` if a launcher-free route exists.

Interfaces produced: `logactions::fetch_invocation(&Path) -> Invocation`,
`logactions::push_invocation(&Path) -> Invocation`; Slint callbacks `fetch-clicked`, `pull-clicked`,
`push-clicked`; Slint property `pull-enabled`.

## Spec coverage

- Behaviour 1 (three buttons): task 1, `log.slint`.
- Behaviour 2 (invocations): task 1, `logactions.rs` and the callbacks in `log.rs`.
- Behaviour 3 and 4 (refresh on exit, Log stays usable): task 1, `spawn_launcher_then` with a weak handle.
- Behaviour 5 (chained dialogs): nothing to build. Each launcher process is separate.
- Behaviour 6 (bare): task 1, `pull-enabled`.
- Behaviour 7 (launcher cannot start): provided by `spawn_launcher_then`.
- Changes, divergences row: task 1.
- Testing: task 1.
