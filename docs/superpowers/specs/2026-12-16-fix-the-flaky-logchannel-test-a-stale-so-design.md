# Fix the flaky logchannel test a_stale_socket_file_is_replaced

Issue: #201

## Goal

`logchannel::tests::a_stale_socket_file_is_replaced` in
`crates/koopagit-dialogs/src/logchannel/mod.rs` passes every time, also when it runs beside the
rest of the workspace's tests. The cause was found before this spec was written (below), and the
fix addresses that cause, not its timing.

## The cause

### Reproduced

The failure reproduces on Linux, not only on macOS. On the spec session's machine (Linux, WSL2,
rustc 1.100.1), this loop failed 20 times in 150 runs:

```sh
for i in $(seq 1 150); do
  cargo test -q -p koopagit-dialogs --lib --locked 2>&1 | grep -E "panicked|FAILED"
done
```

Every failure was the same panic, at `mod.rs:313`:

```
assertion `left == right` failed
  left: Refused
 right: NoWindow
```

Line 313 is the first `send_to` in the test, right after it makes a stale socket file:

```rust
// A window that ended without removing its socket.
drop(std::os::unix::net::UnixListener::bind(&sock).unwrap());
assert!(sock.exists());
assert_eq!(send_to(&settings, &request()), Sent::NoWindow);
```

`Refused` means that `UnixStream::connect` to the stale socket succeeded, and the read of the
answer then failed at once. The whole run still took under a second, so no read waited for
`ANSWER_TIMEOUT`. Running only the logchannel tests never fails.

### Why a dropped listener still answers

Dropping the `UnixListener` closes this process's file descriptor. The kernel closes the socket
only when every descriptor of it is closed. Many other tests in the same binary start processes
(`git`, `sh`) on other threads. Starting a process forks first: the child gets a copy of every
open descriptor, and the descriptors marked close-on-exec are closed only when the child runs its
program. When the test binds and drops its listener while another thread is between that fork
and the exec, the child holds the listening socket for that short time. A `connect` in that time
succeeds. The child then runs its program, the socket closes, and the connection is reset: the
read fails, and `send_to` returns `Refused`.

On macOS the time can be longer. Rust's standard library cannot create a socket and mark it
close-on-exec in one step there, so a child forked between the two steps keeps the socket for
its whole life.

A probe program confirmed this on Linux. It bound and dropped a `UnixListener` 20,000 times and
connected to the socket file after each drop. With no process started, no connect succeeded.
With four threads starting `true` in a loop, 464 connects succeeded.

The same cause can also fail the test one line later. When `Server::start` finds the stale file
still answering, it returns `ListenError::Taken`, and `listen_at(...).unwrap()` panics.

### What the log-channel code does about it

Nothing needs to change in `logchannel/unix.rs` or in `logchannel/mod.rs` outside the tests. In
a real launch, a socket file is stale because its window's process ended, and the kernel closed
the socket with that process. A copy held by a child that has not run its program yet lives for
microseconds after that. When a launch meets one anyway, `log::run` already copes: `send` says
`Refused`, `listen` says `Taken`, the second `send` says `Refused`, and the launch opens its own
window without a channel (`crates/koopagit-dialogs/src/log.rs:1844`-`1857`). The next launch
finds the file stale and replaces it.

The rest of the test is safe. A dropped `Listener` removes its socket file before `drop`
returns, so the later `send_to` calls find no file and get `NoWindow`, whatever a child still
holds. The `replaced` server keeps its listening socket open on its accept thread, so the file
system cannot give its inode number to the `newer` socket file. `drop(replaced)` therefore never
mistakes `newer`'s file for its own.

## Changes

All changes are in the `tests` module of `crates/koopagit-dialogs/src/logchannel/mod.rs`.

- **A new test helper, `make_stale_socket(path: &Path)`, under `#[cfg(unix)]`.** It binds a
  `UnixListener` at `path` and drops it, as the test does today. Then it waits until
  `UnixStream::connect(path)` fails: it tries every 10 ms, for at most `ANSWER_TIMEOUT` (5 s).
  When the socket still answers after that, it panics with
  `"the stale socket at {path} still answers after {ANSWER_TIMEOUT:?}"`. Its doc comment says why
  it waits, in two or three sentences: another test may be starting a process, and the child
  holds a copy of the socket until it runs its program.
- **`a_stale_socket_file_is_replaced` makes its stale file with the helper.** The line
  `drop(std::os::unix::net::UnixListener::bind(&sock).unwrap());` becomes
  `make_stale_socket(&sock);`. The comment above it stays. Every assertion of the test stays as
  it is, including `send_to(...) == Sent::NoWindow` right after.
- No other test changes. `a_listener_receives_a_sent_request` creates no stale socket.

### Left alone

- The log-channel code itself (see "What the log-channel code does about it").
- `CHANGELOG.md`: only a test changes, and nothing a person uses behaves differently.
- `docs/divergences.md`: nothing here differs from TortoiseGit.

## Verification

- Before the change, the build session runs the loop from "Reproduced" and sees the test fail at
  least once, as above. When 150 runs show no failure on its machine, it says so in the pull
  request and goes on.
- After the change, the same loop runs 150 times with no failure of any test.
- `cargo test -p koopagit-dialogs --lib logchannel` passes.
- The contract's `verify` command passes: `cargo fmt --all --check`,
  `cargo clippy --workspace --all-targets --locked -- -D warnings` and
  `cargo test --workspace --locked`.
- The pull request's description gives the failure count before and after the change, with the
  loop that counted them.

## To-dos

None.

## Decisions

### Decision 1: Is the fix in the test or in the log-channel code?

- **In the test.** The test assumes that a dropped listener stops answering at once. In a
  process that starts other processes on other threads, that is not true.
- **In the log-channel code.** For example, `send_to` could answer `NoWindow` when a connection
  closes with no answer, or `Server::start` could retry a socket that answers once.

**Recommended:** in the test.
**Chosen:** in the test.
**Why:** the stale socket a real launch meets belongs to a process that ended, and its socket
is already closed. The code already copes with the rare case where it is not (the launch opens
its own window). A change there would make `send_to` guess why a connection closed, and a window
that closes the connection on purpose would then look like no window.

### Decision 2: How does the test make a stale socket that stays stale?

- **Bind and drop a listener, then wait until it stops answering.** The file is a real stream
  socket that a window left behind, as today. The wait is bounded, and it ends as soon as every
  copy of the socket is closed.
- **Make the file with `UnixDatagram::bind`.** A stream connect to a datagram socket always
  fails, so nothing needs to wait. But the file is no longer what a window leaves behind, so the
  test checks a different case from the one it names.
- **Keep other tests from starting processes while this one runs**, with a shared lock. Every
  test that starts a process, in this crate and in `koopagit-core`, would have to take it.

**Recommended:** bind and drop a listener, then wait until it stops answering.
**Chosen:** bind and drop a listener, then wait until it stops answering.
**Why:** it keeps the test's case real and touches only this test. On Linux the wait lasts at
most the time a child takes to run its program. On macOS a child that kept the socket lives as
long as its program, and the processes the tests start end well within 5 seconds.
