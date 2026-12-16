# Plan: fix the flaky logchannel test a_stale_socket_file_is_replaced

## Goal

Make `a_stale_socket_file_is_replaced` pass every time, by waiting until its stale socket stops answering.

## Spec

`docs/superpowers/specs/2026-12-16-fix-the-flaky-logchannel-test-a-stale-so-design.md`, sections "Changes" and "Verification".

## Drift

None. Before the change, 150 runs of the spec's loop showed 11 panic lines on the build machine.

## Global constraints

- Only the `tests` module of `crates/koopagit-dialogs/src/logchannel/mod.rs` changes.
- The helper is under `#[cfg(unix)]`, polls every 10 ms, and waits at most `ANSWER_TIMEOUT` (5 s).
- The panic text is "the stale socket at {path} still answers after {ANSWER_TIMEOUT:?}".
- No change to `CHANGELOG.md` or `docs/divergences.md`.

## File list

- `crates/koopagit-dialogs/src/logchannel/mod.rs`: new test helper `make_stale_socket`, used by the stale-socket test.

## Tasks

### Task 1: the stale socket helper

Deliverable: `make_stale_socket(path)` binds and drops a listener, then waits until a connect fails. The stale-socket test uses it. Implements the spec's "Changes". Produces no interface for other tasks.
