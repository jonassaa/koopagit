# Cut the release compile time of `koopagit-dialogs` and the UI crates

Issue: #196

## Goal

The release build of `koopagit-dialogs`, of the ten UI crates it depends on, and of the programs
that link it takes less time than it does today. The dialogs stay as responsive as they are now.

The change is one setting: the ten UI crates (`koopagit-ui`, `koopagit-ui-common` and the eight
`koopagit-ui-*` dialog crates) are built at `opt-level = "s"` in the release profile.
`koopagit-dialogs`, the programs and every external crate keep today's settings.

`docs/ui-crates.md` gets a new section that records what made the release build slow, what was
changed, and the times and peak memory before and after.

## What the measurements show

These numbers were measured while writing this spec, to choose the change. The build measures
again (see "How the build measures") and records its own numbers in `docs/ui-crates.md`.

Machine: AMD Ryzen 9 9950X3D (16 cores, 32 threads, 125 GB), Ubuntu 24.04.5 on WSL2, rustc
1.100.1, commit `459bc45`, the committed style (`fluent` on Linux), `-j3`. The command is the build
of `scripts/package-release.sh` for the host, without `--target`:
`cargo build --release --locked -j3 -p koopagit-shell -p koopagit-proc -p koopagit-merge -p koopagit-askpass`,
with `scripts/rustc-peak-rss.sh` as the wrapper and `--timings`.

### Where the time goes today

- The whole clean build takes 417 s. Most external crates are built in the first 220 s. The ten
  UI crates run from 171 s to 398 s. `koopagit-dialogs` starts at 380 s and ends at 414 s. The four
  programs take 0.6 to 2.7 s each, and the build ends at 417 s.
- **`koopagit-dialogs` is not the slow compile.** It takes 33 s: 7 s in the front end and 26 s in
  code generation, at 1.2 GB. It starts while the last UI crates are still compiling. Cargo starts
  a crate as soon as the metadata of its dependencies is ready, before their code generation ends.
  Only 19 s of the build come after the last UI crate.
- **This also explains the 13 minutes in the issue.** Run 49779665505 was before the UI split.
  Cargo prints "Compiling koopagit-dialogs" when the compile starts, and that happened when
  `koopagit-ui`'s metadata was ready. The span from that line to "Finished" therefore held the
  rest of `koopagit-ui`'s compile, which is mostly code generation, as well as `koopagit-dialogs`
  and the programs.
- **The ten UI crates are the cost.** They take 517 s of compiler time together (the Log crate
  91 s, the others 9 to 73 s). Each spends 75 to 80% of its time in code generation.
- **In code generation, ThinLTO is a large share.** A phase profile of `koopagit-ui-remote`
  (`-Z time-passes`, run alone): 27.3 s in total, of which the front end is about 11 s, LLVM's
  optimisation passes 5.3 s and the ThinLTO step that joins the 16 code units 10.4 s.
- The programs each take under 3 s. Making a program link fewer dialogs cannot save more than
  that, because `koopagit-dialogs` is compiled once for all four.

### The settings tried

Each row rebuilds the KoopaGit crates (the ten UI crates, `koopagit-dialogs` and the programs),
with the external crates already built. "UI and dialogs" means the setting was applied to the ten
UI crates and to `koopagit-dialogs`; "UI only" means only to the ten UI crates. The setting was
given on the command line with `--config profile.release.package.<name>.<key>=<value>`.

| Setting | Applied to | Wall time | UI crates' compile time, added up | Largest UI compile's peak | `koopagit-dialogs` |
|---|---|---|---|---|---|
| Today: `opt-level = 3`, 16 code units | none | 206.7 s | 517 s | 2236 MB | 32.4 s |
| `opt-level = 2` | UI and dialogs | 211.8 s | 486 s | 2218 MB | 32.2 s |
| `opt-level = 1` | UI and dialogs | 179.5 s | 445 s | 2184 MB | 38.2 s |
| `opt-level = "s"` | UI and dialogs | 166.6 s | 417 s | 2180 MB | 28.5 s |
| `opt-level = "s"` | UI only | 173.7 s | 408 s | 2181 MB | 28.5 s |
| `opt-level = "s"`, `codegen-units = 4` | UI only | 169.8 s | 399 s | 2182 MB | 28.7 s |
| `opt-level = 3`, `codegen-units = 1` | UI and dialogs | 201.9 s | 441 s | 2751 MB | 55.7 s |
| `opt-level = "s"`, `codegen-units = 1` | UI and dialogs | 146.0 s | 333 s | 2665 MB | 35.8 s |
| `opt-level = 0` | UI and dialogs | 67.4 s | 149 s | 2025 MB | 7.1 s |

One more run was a whole clean build with `lto = "off"` for the whole release profile and
`opt-level = "s"` on the UI crates: 308 s against 417 s today (26% less). The UI crates took
341 s together, and `koopagit-proc` grew from 145 MB to 164 MB.

What the table shows:

- `opt-level = "s"` is the fastest of the optimising levels. It cuts the UI crates' compile time
  by about 21%, and memory stays the same.
- `koopagit-dialogs` gets faster when only the UI crates change (32.4 s to 28.5 s). Setting it to
  `"s"` as well saves nothing more.
- One code unit (`codegen-units = 1`) skips ThinLTO, but each compile needs about 20% more memory,
  and `koopagit-dialogs` gets much slower. Four code units save almost nothing.
- `opt-level = 0` saves the most (71% of the UI crates' time), but the generated code then runs
  without optimisation (Decision 2).

## Changes

### Workspace `Cargo.toml`

Ten new sections, one for each UI crate, after the `[profile.dev.package.*]` sections, in the same
order as those:

```toml
[profile.release.package.koopagit-ui]
opt-level = "s"
```

and the same for `koopagit-ui-common`, `koopagit-ui-log`, `koopagit-ui-commit`,
`koopagit-ui-refs`, `koopagit-ui-refbrowse`, `koopagit-ui-files`, `koopagit-ui-diff`,
`koopagit-ui-remote` and `koopagit-ui-extras`.

A comment above the first one says, in the style of the comment above the dev sections: the
generated Slint code spends most of its release compile in LLVM, and `"s"` cuts that by about a
fifth with no change in memory; the Slint runtime, the renderer and `koopagit-dialogs` keep
`opt-level = 3`; see `docs/ui-crates.md`, section 8.

No other profile setting changes. There is still no `[profile.release]` section of its own.

### `docs/ui-crates.md`

- **New section "8. The release profile"**, after section 7. It has:
  - **What made the release build slow.** The findings of "Where the time goes today" above, in
    the document's words: `koopagit-dialogs` takes about half a minute and starts before the UI
    crates end; the UI crates' code generation is the cost; the ThinLTO share; and why the issue's
    13-minute span held `koopagit-ui`'s own compile.
  - **The settings tried.** The table of "The settings tried" above, with the machine, the date
    (2026-12-16), the commit `459bc45` and the command. A sentence says these runs rebuild only
    the KoopaGit crates, so their wall times are not the whole build's.
  - **What was changed and why.** `opt-level = "s"` for the ten UI crates, and why not `0`, one
    code unit, `lto = "off"`, `koopagit-dialogs` itself, a split of `koopagit-dialogs`, or fewer
    dialogs per program (one or two sentences each, from the decisions below).
  - **Before and after.** The build's own numbers (see "How the build measures"): the whole
    build's wall time, the span from the start of `koopagit-dialogs` to the end of the build, the
    time after the last UI crate, each UI crate's and `koopagit-dialogs`' compile time and peak,
    the whole build's peak memory, and the size of the four programs.
  - **The runtime check.** How to check that the dialogs stay responsive after a change to the
    UI crates' profile: the steps of the to-do below, on a Mac, against a build of the base.
- **Section 2, "How to measure".** One paragraph says how to get the time per phase:
  `--timings` on the release build gives each compile's front end and code generation, and its
  start and end.
- **Section 5, "The settings that carry over".** A new claim: **`opt-level = "s"` for the UI
  crates in release.** In `cargo build --release -v`, the compile lines of the ten UI crates have
  `-C opt-level=s`, and the compile line of `koopagit_dialogs` has `-C opt-level=3`.
- **Section 6, "Adding a dialog".** The checklist gets one more line: a
  `[profile.release.package.<name>] opt-level = "s"` entry in the workspace `Cargo.toml`.
- **The opening and section 3** stay as they are. Section 3 is the record of the split.

### Left alone

- `koopagit-dialogs`' code, the `.slint` files and the crate layout.
- `scripts/package-release.sh`, `integrations/macos/build.sh`, `install.sh` and `install.ps1`.
  They build in the workspace, so they get the new setting on their own. This includes
  `koopagit update --from-source` and local `cargo build --release`.
- `.github/workflows/*`, `breeze.yml`, `CLAUDE.md` and `CONTRIBUTING.md`.
- The dev profile. `cargo test` and `cargo clippy` do not use the release profile.
- `scripts/rustc-peak-rss.sh`.
- `CHANGELOG.md`: the programs work the same, and only the time to build them changes.
- `docs/divergences.md`: this is not a difference from TortoiseGit.

## How the build measures

As section 2 of `docs/ui-crates.md` says, from a clean target directory, with `-j3`, on the
machine the build runs on, with the style the build scripts choose on that machine (no
uncommitted change to any `build.rs`). The base is commit `459bc45` (main before this item), built
in a separate worktree and target directory on the same machine.

1. **The release build**, twice on the base and twice on the finished branch:
   `cargo clean`, then
   `time env RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/release.log cargo build --release --locked -j3 --timings -p koopagit-shell -p koopagit-proc -p koopagit-merge -p koopagit-askpass`.
   `scripts/rustc-peak-rss.sh` needs `/usr/bin/time`. Without it the log stays empty, and the
   build installs GNU time or says that it cannot measure.
2. **From each run**: the wall time of the whole command; from the wrapper's log, each UI crate's
   and `koopagit-dialogs`' compile time and peak memory; from the `--timings` report, the start of
   `koopagit-dialogs`, the end of the last UI crate and the end of the build, and the front end and
   code generation time of each of these compiles.
3. **The whole build's peak**: during one run of each, the loop of section 2 that adds up the
   resident memory of every process under `cargo` once a second and keeps the highest sum.
4. **The size of the four programs** in `target/release/`, after one run of each.

`docs/ui-crates.md` gives both runs' wall times, so a reader sees the spread between runs. It
names the machine, the OS, rustc, the style and the commits.

The aim is about a fifth less compile time in the UI crates and no more memory than today, as the
table above found. It is an expectation, not a gate. If the build measures less than a tenth of a
saving, or more memory, it records the numbers and stops with a question for a person instead of
choosing another setting on its own.

## Verification

- The contract's `verify` command passes:
  `cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked`.
- **The setting reaches the right crates.** In `cargo build --release --locked -v -p koopagit-proc`,
  the compile lines of the ten UI crates have `-C opt-level=s`, and the compile lines of
  `koopagit_dialogs` and of the external crate `i_slint_core` have `-C opt-level=3`.
- **The release programs start.** After the release build, `target/release/koopagit-proc --version`
  prints the workspace version.
- **`docs/ui-crates.md`** has section 8 with measured numbers in every table cell.

## To-dos

- **Check by hand that the dialogs are as fast as before.** Who: the owner. When: before the
  merge. Build this branch and `main` in release on a Mac (`integrations/macos/build.sh`, or
  `cargo build --release -p koopagit-proc`), since a Mac has the `cupertino` style with the
  largest generated code. With each build: open the Log on a large repository (for example a
  clone of `rust-lang/rust`) and scroll quickly to the end and back; open the Commit dialog with
  many changed files; and open a diff of a large file. If a dialog is visibly slower on the
  branch, do not merge: say which one in the item, so the setting can be changed. What does not
  work until it is done: nothing breaks, but without the check a slowdown in the dialogs could
  ship unnoticed.

## Decisions

### Decision 1: Which crates get a release setting of their own?

- **The ten UI crates only.** `koopagit-dialogs`, the programs and the external crates keep
  today's settings.
- **The ten UI crates and `koopagit-dialogs`**, as the issue suggests trying.
- **The whole release profile**, for example `lto = "off"` for every crate.

**Recommended:** the ten UI crates only.
**Chosen:** the ten UI crates only.
**Why:** the UI crates are where the time goes (517 s of compiler time against 33 s for
`koopagit-dialogs`). `koopagit-dialogs` gets faster on its own when the UI crates change, and `"s"`
on it saved nothing more (28.5 s either way). It holds the program's own logic: the log walk, the
diff and the filters, whose speed users feel. A whole-profile change such as `lto = "off"` saves
more (26% of the whole build), but it also changes the code of the Slint runtime, the renderer and
`gix`, and it made `koopagit-proc` 13% larger.

### Decision 2: Which optimisation level do the UI crates get?

- **`opt-level = "s"`.** About 21% less compile time in the UI crates, the same memory. The code
  is still optimised, for size.
- **`opt-level = 1`.** About 14% less.
- **`opt-level = 0`.** About 71% less, and `koopagit-dialogs` drops from 32 s to 7 s. The
  generated code runs without optimisation, and that includes the Slint property and binding code
  that is compiled into each UI crate.
- **Keep `opt-level = 3`** and change something else.

**Recommended:** `opt-level = "s"`.
**Chosen:** `opt-level = "s"`.
**Why:** it is the fastest of the levels that still optimise, and it keeps memory where it is, so
three compiles still fit the 7 GB of a hosted macOS runner. The generated code mostly calls into
the Slint runtime, which keeps `opt-level = 3`. `opt-level = 0` saves much more, but the generated
code is what runs when the Log scrolls and the bindings update, and the issue asks that the dialogs
stay as responsive. A person who prefers the larger saving can choose `0` in a revise. The runtime
check in the to-do then matters more.

### Decision 3: How many code units do the UI crates use?

- **Today's 16** (cargo's default for release).
- **One.** Skips ThinLTO.
- **Four.**

**Recommended:** today's 16.
**Chosen:** today's 16.
**Why:** one code unit saves another 15 points of compile time with `"s"` (36% less than today in
all), but each compile needs
about 20% more memory (the Log crate 2665 MB against 2180 MB here). On the macOS runner the Log
crate needs 2.7 GB in release today, and the whole build 5.9 GB of the 7 GB. 20% more could push
three parallel compiles over the limit. Four code units saved 2% and are not worth a setting.

### Decision 4: Is `koopagit-dialogs` split, or does each program link fewer dialogs?

- **Neither.**
- **Split `koopagit-dialogs`** by dialog, as the UI crates were split.
- **Make each program depend only on the dialogs it needs.**

**Recommended:** neither.
**Chosen:** neither.
**Why:** `koopagit-dialogs` takes 33 s, and it overlaps the UI crates for about 18 of them. Only 19 s of
the build come after the last UI crate, so a split could save at most those seconds, and it
would add crates to keep. `koopagit-dialogs`
is compiled once for all four programs, and each program's own compile and link take under 3 s,
so a program that needs fewer dialogs saves at most those seconds.

### Decision 5: What is the base of the before-and-after numbers?

- **Commit `459bc45` (main before this item), on the build's machine, twice each.**
- **The Release workflow's run 49779665505**, as in the issue.

**Recommended:** `459bc45` on the build's machine.
**Chosen:** `459bc45` on the build's machine.
**Why:** the issue asks for the command `scripts/package-release.sh` runs, at `-j3`. Run
49779665505 was before the UI split, and its span held `koopagit-ui`'s own compile, so it does
not compare with any build after the split. Two runs of each show the spread between runs. The
Release workflow has not run since the split. Its runner times are not part of this item.

### Decision 6: Where does the record go in `docs/ui-crates.md`?

- **A new section 8, "The release profile"**, and one line each in sections 2, 5 and 6.
- **Into section 3's release table.**

**Recommended:** a new section 8.
**Chosen:** a new section 8.
**Why:** section 3 records the split, measured with the `cupertino` style on a Mac. This item's
numbers come from another machine and another question, and the issue asks for "a section next
to it". The lines in sections 5 and 6 keep the setting from being lost when a crate is added.

### Decision 7: Who checks that the dialogs stay responsive?

- **The owner, by hand on a Mac, before the merge.**
- **The build session.**
- **Nobody.** Trust that `"s"` does not slow the generated code.

**Recommended:** the owner, by hand on a Mac.
**Chosen:** the owner, by hand on a Mac.
**Why:** the issue asks that someone opens the Log on a large repository, scrolls, opens the
Commit dialog and does a diff, and judges that it does not visibly suffer. The build session runs
without a screen and cannot judge that. A Mac has the `cupertino` style, with the largest
generated code.
