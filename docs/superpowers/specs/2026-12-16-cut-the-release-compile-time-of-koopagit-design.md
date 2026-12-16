# Release build time and memory of `koopagit-dialogs` and the UI crates: measure, and keep the profile

Issue: #196

## Goal

The issue asks why the release build of `koopagit-dialogs` and the programs that link it is slow,
and what to change. The owner's answer to the first draft of this spec settles the direction:
**memory matters more than time, and the optimisation level stays as it is.**

So this item changes no build setting. The workspace keeps its release profile (`opt-level = 3`,
16 code units, no `[profile.release]` section). The item measures where the release build's time
and memory go, tries the settings the issue lists, and records the result in `docs/ui-crates.md`,
so the next person does not repeat the work and knows which settings do not help.

The result is: no profile setting at `opt-level = 3` lowers the memory of the release build. What
holds the memory down is the size of each UI crate's generated code, which is what the UI split
(#192 to #195) already did.

## What the measurements show

These numbers were measured while writing this spec. The build measures again (see "How the build
measures") and records its own numbers.

Machine: AMD Ryzen 9 9950X3D (16 cores, 32 threads, 125 GB), Ubuntu 24.04.5 on WSL2, rustc
1.100.1, commit `459bc45`, the committed style (`fluent` on Linux), `-j3`. The command is the build
of `scripts/package-release.sh` for the host, without `--target`:
`cargo build --release --locked -j3 -p koopagit-shell -p koopagit-proc -p koopagit-merge -p koopagit-askpass`,
with `scripts/rustc-peak-rss.sh` as the wrapper and `--timings`.

### Where the time goes

- The whole clean build takes 416 s. The ten UI crates run from 171 s to 398 s.
  `koopagit-dialogs` starts at 380 s, ends at 414 s and takes 33 s. The four programs take 0.6 to
  2.7 s each.
- **`koopagit-dialogs` is not the slow compile.** It starts while the last UI crates still
  compile, because cargo starts a crate when its dependencies' metadata is ready, before their code
  generation ends. Only 19 s of the build come after the last UI crate.
- **This explains the 13 minutes in the issue.** Run 49779665505 was before the UI split. The span
  from "Compiling koopagit-dialogs" to "Finished" held the rest of `koopagit-ui`'s own compile.
- **The ten UI crates are the cost:** 517 s of compiler time added up. Each spends 75 to 80% of
  its time in code generation. A phase profile of `koopagit-ui-remote` (`-Z time-passes`): 27.3 s
  in total, about 11 s in the front end, 5.3 s in LLVM's optimisation passes and 10.4 s in the
  ThinLTO step that joins the 16 code units.
- The programs each take under 3 s, so making a program link fewer dialogs saves at most that.

### Where the memory goes

- The whole build's peak memory, summed over every process under `cargo` once a second, is 5075
  MB. The runner has 7 GB. The largest single compile is the Log crate at 2.2 GB, then
  `koopagit-ui-diff` at 1.9 GB. `koopagit-dialogs` needs 1.2 GB.
- In the phase profile of `koopagit-ui-remote`, memory is already 1.5 GB when code generation
  starts, and the compile's peak is 1.47 GB. The peak is rustc's front end on the generated code
  (type checking, MIR and monomorphisation), not LLVM. The same holds for the other UI crates,
  whose peak does not change with the setting.

### The settings tried

Each run rebuilds the KoopaGit crates (the ten UI crates, `koopagit-dialogs` and the programs)
with the external crates built. The setting was given on the command line with
`--config profile.release.package.<name>.<key>=<value>`, for the ten UI crates, and for
`koopagit-dialogs` too where the row says so.

| Setting | Applied to | Wall time | UI crates' compile time, added up | Largest UI compile's peak | `koopagit-dialogs` |
|---|---|---|---|---|---|
| Today: `opt-level = 3`, 16 code units | none | 206.7 s | 517 s | 2236 MB | 32.4 s |
| `opt-level = 2` | UI and dialogs | 211.8 s | 486 s | 2218 MB | 32.2 s |
| `opt-level = 1` | UI and dialogs | 179.5 s | 445 s | 2184 MB | 38.2 s |
| `opt-level = "s"` | UI and dialogs | 166.6 s | 417 s | 2180 MB | 28.5 s |
| `opt-level = 3`, `codegen-units = 1` | UI and dialogs | 201.9 s | 441 s | 2751 MB | 55.7 s |
| `opt-level = "s"`, `codegen-units = 1` | UI and dialogs | 146.0 s | 333 s | 2665 MB | 35.8 s |
| `opt-level = 0` | UI and dialogs | 67.4 s | 149 s | 2025 MB | 7.1 s |

At `opt-level = 3`, with the UI crates' code units changed (a clean build for the first row, then
only the ten UI crates, `koopagit-dialogs` and the programs):

| `codegen-units` for the UI crates | Whole build's peak | Largest UI compile's peak | Wall time of the rebuild |
|---|---|---|---|
| 16 (today) | 5075 MB | 2216 MB | 415.8 s (clean build) |
| 4 | 4832 MB | 2223 MB | 196.1 s |
| 64 | 4749 MB | 2310 MB | 207.0 s |
| 256 | 4770 MB | 2219 MB | 209.8 s |

One more run was a clean build with `lto = "off"` for the whole release profile and
`opt-level = "s"` on the UI crates: 308 s against 417 s, and the largest UI compile at 2169 MB.

What the tables show:

- **No setting lowers the largest compile's memory by more than 2%**, except `opt-level = 0`
  (9%), and `codegen-units = 1`, which raises it by about 20%. The memory is in the front end, so
  the optimisation level and the code units do not reach it.
- Changing the code units at `opt-level = 3` moves the whole build's peak by 5 to 6%, which is the
  spread between runs, since the largest compile does not change. It is not a lever.
- The optimisation level mostly changes time: `"s"` saves about 20% of the UI crates' time, and
  `opt-level = 0` about 70%. The owner chose to keep the level (Decision 2), so none of this ships.
- What does reduce memory is less generated code per crate. The split took the whole build's peak
  from 12954 MB to 5922 MB on a Mac (`docs/ui-crates.md`, section 3). The Log crate is the largest
  remaining compile, and `log.slint` itself would have to shrink to lower it.

## Changes

### `docs/ui-crates.md`

- **New section "8. The release profile"**, after section 7. It has:
  - **What made the release build slow.** The findings of "Where the time goes" above, in the
    document's words, including why the issue's 13-minute span held `koopagit-ui`'s own compile.
  - **Where the memory goes.** The findings of "Where the memory goes" above.
  - **The settings tried.** Both tables above, with the machine, date (2026-12-16), commit
    `459bc45` and command, and one sentence that these runs rebuild only the KoopaGit crates, so
    their wall times are not the whole build's.
  - **What was changed.** Nothing in the profile. A short list says, for each setting, why it
    stays out: `opt-level` below 3 (the owner keeps the level), one code unit (more memory),
    other code unit counts (no change in the largest compile), `lto = "off"` (changes the external
    crates too and makes `koopagit-proc` 13% larger), setting `koopagit-dialogs` (it takes 33 s and
    overlaps the UI crates), splitting `koopagit-dialogs` or linking fewer dialogs per program (at
    most about 19 s, and under 3 s per program).
  - **Before and after.** Because nothing changes, one table of the build's own measurements (see
    below), with the date and commit. No "after" column is shown.
  - **What would lower memory.** One paragraph: only a smaller Log crate does. It says that the
    Log dialog is 11.2 MB of the crate's 11.9 MB, so a change to `log.slint` itself would be a new
    item.
- **Section 2, "How to measure".** One paragraph says how to get the time per phase and the
  whole build's peak for the release build: `--timings`, and the one-second loop already in the
  section.
- **Sections 1 to 7** stay as they are.

### Left alone

- The workspace `Cargo.toml` and every crate's `Cargo.toml`. No profile setting changes.
- `koopagit-dialogs`' code, the `.slint` files and the crate layout.
- `scripts/*`, `integrations/macos/build.sh`, `install.sh`, `install.ps1`, `.github/workflows/*`,
  `breeze.yml`, `CLAUDE.md` and `CONTRIBUTING.md`.
- `CHANGELOG.md`: users see no change. `docs/divergences.md`: this is not a difference from
  TortoiseGit.

## How the build measures

As section 2 of `docs/ui-crates.md` says, from a clean target directory, with `-j3`, on the
machine the build runs on, with the style the build scripts choose on that machine (no
uncommitted change to any `build.rs`). The build measures the unchanged workspace on the finished
branch, which equals commit `459bc45` in everything but the new docs.

1. **The release build**, twice:
   `cargo clean`, then
   `time env RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/release.log cargo build --release --locked -j3 --timings -p koopagit-shell -p koopagit-proc -p koopagit-merge -p koopagit-askpass`.
   `scripts/rustc-peak-rss.sh` needs `/usr/bin/time`. Without it the log stays empty, and the
   build installs GNU time or says that it cannot measure.
2. **From each run**: the wall time of the whole command; from the wrapper's log, each UI crate's
   and `koopagit-dialogs`' compile time and peak memory; from the `--timings` report, the start of
   `koopagit-dialogs`, the end of the last UI crate and the end of the build.
3. **The whole build's peak**: during one run, the loop of section 2 that adds up the resident
   memory of every process under `cargo` once a second and keeps the highest sum.

The tables of this spec are not re-run: they are the record of the settings tried on this
machine, and section 8 copies them with the date. Only the table of the unchanged build is
measured again.

## Verification

- The contract's `verify` command passes:
  `cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked`.
- **No profile change.** `git diff main --stat` shows only `docs/ui-crates.md` and the spec and
  plan files under `docs/superpowers/`. The workspace `Cargo.toml` and `Cargo.lock` are unchanged.
- **`docs/ui-crates.md`** has section 8 with a measured number in every table cell.

## To-dos

None.

## Decisions

### Decision 1: What does this item change in the build?

- **Nothing in the profile.** It records the measurements and the findings in `docs/ui-crates.md`.
- **A per-crate release setting** for the UI crates, as the first draft proposed.
- **A whole-profile change** such as `lto = "off"`.

**Recommended:** nothing in the profile.
**Chosen:** nothing in the profile.
**Why:** the owner answered that memory matters more than time and that the optimisation level
stays. Every other setting the issue lists changes time, not memory (the tables above). The
settings that do change time are the optimisation level, which the owner keeps, and `lto = "off"`,
which also changes the external crates and the size of the programs. The record is still worth
having: it answers the issue's question of what made the build slow and shows which settings do
not help.

### Decision 2: Which optimisation level do the UI crates and `koopagit-dialogs` get?

- **Keep `opt-level = 3`**, as today.
- **`opt-level = "s"`** for the UI crates: about 20% less compile time, the same memory.
- **`opt-level = 0`**: about 70% less time and 9% less memory, with unoptimised generated code.

**Recommended:** keep `opt-level = 3`.
**Chosen:** keep `opt-level = 3`.
**Why:** this differs from the first draft, which recommended `"s"`. The owner's answer settled
it: "time is not so much the issue as memory usage, keep the opt level". The measurements agree
that `"s"` does not lower memory (2236 MB to 2180 MB for the largest compile).

### Decision 3: How many code units do the UI crates use?

- **Today's 16** (cargo's default for release).
- **One.** Skips ThinLTO, and needs about 20% more memory per compile.
- **4, 64 or 256.** The largest compile stays at 2.2 to 2.3 GB.

**Recommended:** today's 16.
**Chosen:** today's 16.
**Why:** memory is the concern. One unit raises it. The other counts leave the largest compile
where it is, and the whole build's peak moved by 5 to 6%, which is within the spread between runs.
A setting that gives no clear gain is one more thing to keep.

### Decision 4: Is `koopagit-dialogs` split, or does each program link fewer dialogs?

- **Neither.**
- **Split `koopagit-dialogs`** by dialog, as the UI crates were split.
- **Make each program depend only on the dialogs it needs.**

**Recommended:** neither.
**Chosen:** neither.
**Why:** `koopagit-dialogs` needs 1.2 GB and takes 33 s, and only 19 s of the build come after the
last UI crate, so a split could save at most that in time and would not lower the peak, which the
Log crate sets. `koopagit-dialogs` is compiled once for all four programs, and each program's own
compile and link take under 3 s.

### Decision 5: Does the Log crate get smaller in this item?

- **No.** The item records that only a smaller Log crate lowers the peak.
- **Yes.** Split `log.slint` or simplify its markup.

**Recommended:** no.
**Chosen:** no.
**Why:** the Log dialog is 11.2 MB of the crate's 11.9 MB, so shrinking it means changing its
markup, which is a design change to a dialog users see. The issue is about the build's settings
and its record. The whole build peaks at 5.1 GB here and 5.9 GB on the Mac of section 3, under
the runner's 7 GB. A person can file a new item if that margin is not enough.

### Decision 6: What is the base of the numbers in section 8?

- **Commit `459bc45`, on the build's machine, twice.**
- **The Release workflow's run 49779665505**, as in the issue.

**Recommended:** `459bc45` on the build's machine.
**Chosen:** `459bc45` on the build's machine.
**Why:** the issue asks for the command `scripts/package-release.sh` runs, at `-j3`. Run
49779665505 was before the UI split and does not compare with any build after it. Two runs show
the spread between runs. The Release workflow has not run since the split, so no runner time is
part of this item.

### Decision 7: Where does the record go in `docs/ui-crates.md`?

- **A new section 8, "The release profile".**
- **Into section 3's release table.**

**Recommended:** a new section 8.
**Chosen:** a new section 8.
**Why:** section 3 records the split, measured with the `cupertino` style on a Mac. These numbers
come from another machine and another question, and the issue asks for "a section next to it".
