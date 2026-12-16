# The UI crates

The dialogs' Slint markup is compiled to Rust in several crates, so that no
single compile needs too much memory. The hosted macOS runners have 3 cores
and 7 GB of memory, and one compile of all the markup needed 9.6 GB.

| Crate | Holds |
|---|---|
| `koopagit-ui-common` | The shared Slint files: the theme, the window frame, the keys, the shared widgets, and every global and struct that more than one dialog uses. |
| `koopagit-ui-log` | `log.slint`: the Log, Statistics and Notes dialogs. |
| `koopagit-ui-commit` | `commit.slint` and `rebase.slint`: the Commit and Rebase dialogs. |
| `koopagit-ui-refs` | `refs.slint`, `reset.slint` and `worktree.slint`: the Switch, Branch/Tag, Merge, Abort Merge, Stash, Reset, New Worktree and Worktree List dialogs. |
| `koopagit-ui-refbrowse` | `refbrowse.slint`, `subupdate.slint`, `subadd.slint` and `subdiff.slint`: the RefLog, Browse References, Delete Remote Tag, Submodule Update, Submodule Add, Request Pull and Submodule Diff dialogs. |
| `koopagit-ui-files` | `files.slint` and `listprogress.slint`: the File List, LFS Locks, Clean, Ignore, Working Tree, Create Repository and Input dialogs, and the list progress window. |
| `koopagit-ui-diff` | `filediff.slint` and `viewers.slint`: the File Diff dialog, and the Diff, Conflict, Unified Diff and Blame viewers. |
| `koopagit-ui-remote` | `sync.slint`, `push.slint`, `pullfetch.slint` and `clone.slint`: the Sync, Push, Pull/Fetch and Clone dialogs. |
| `koopagit-ui` | Every dialog that is not yet in a crate of its own. |

`koopagit-dialogs` depends on all nine and re-exports them (`pub use
koopagit_ui::*;` and so on), so its code reaches every type as `crate::X`.
Every dialog crate depends only on `koopagit-ui-common`, so cargo can compile
all eight in parallel (with `-j3`, three at a time).

## 1. How the UI crates fit together

The crates use Slint's library mode: the `experimental-module-builds` feature
of `slint-build` 1.18.

- `koopagit-ui-common` is built with
  `CompilerConfiguration::as_library("koopagit_ui_common")`. Its entry file is
  `ui/lib.slint`, which exports every shared global, struct and widget.
- Its `Cargo.toml` has `links = "koopagit_ui_common"`. Without a `links` key,
  cargo does not pass the library's `SLINT_LIBRARY_*` build metadata to the
  build scripts of the crates that depend on it.
- The library name, the `links` value and the import name are the same string,
  `koopagit_ui_common`. The compiler looks up `DEP_<NAME>_SLINT_LIBRARY_NAME`
  and does not replace `-`, so the name has `_` where the crate name has `-`.
- The other UI crates import shared things with
  `import { … } from "@koopagit_ui_common";`, never from the common crate's
  files by a relative path.
- **The root file rule.** Only the imports of a crate's **root** `.slint` file
  (`dialogs.slint` in `koopagit-ui` and the six dialog crates of parts 1 to 3,
  `koopagit-ui-commit`, `koopagit-ui-refs`, `koopagit-ui-refbrowse`,
  `koopagit-ui-files`, `koopagit-ui-diff` and `koopagit-ui-remote`, and
  `log.slint` in `koopagit-ui-log`) make
  the compiler use the library's types. When the root file imports from
  `"@koopagit_ui_common"`, every global and struct the library exports is
  matched by name in the whole compile. The crate then generates no code for
  it, and its generated code uses `koopagit_ui_common::FileRow`,
  `koopagit_ui_common::Theme` and so on. A crate whose root file does not
  import from the library gets its own copy of each type. Slint reports no
  error for that: the duplicate shows up later, as a type mismatch in
  `koopagit-dialogs`. `koopagit-ui`'s `dialogs.slint` therefore imports every
  shared global and struct by name, even where it does not use them itself.
- **Widgets are compiled once per crate.** Components are not shared as Rust
  types. Each crate compiles the widgets it uses (`FileList`, `DiffPaneView`,
  `KoopaWindow`, …) from the library's `.slint` source. The common crate also
  generates code for every widget its entry file exports, because library mode
  keeps every exported component. That costs 1.4 MB of generated code, and it
  compiles in under 3 seconds.
- The feature is experimental in Slint, and a Slint update can change or
  remove it. Check the build on each Slint update. The settings below are the
  ones to look at first.

### Adjustments to the plan

- **`KeyMenu` is not exported by the library.** It inherits `PopupWindow`, and
  library mode makes every exported widget a top-level component, which a
  `PopupWindow` cannot be ("PopupWindow cannot be the top level"). Its four
  users (`filediff`, `rebase`, `subdiff`, `sync`) import it from
  `"../../koopagit-ui-common/ui/remote_widgets.slint"`. `rebase.slint` is now
  in `koopagit-ui-commit`, `subdiff.slint` in `koopagit-ui-refbrowse`,
  `filediff.slint` in `koopagit-ui-diff` and `sync.slint` in
  `koopagit-ui-remote`. Their import paths are the same, because the new crates
  sit beside `koopagit-ui` under `crates/`. No user of `KeyMenu` is left in
  `koopagit-ui`. This gives no second
  `Theme` type: the compiler loads each file once and matches every library
  global by name in the whole compile.
- **Images and the font** are referred to across crates by a relative path:
  `extras.slint` and `welcome.slint` use
  `@image-url("../../koopagit-ui-common/ui/images/…")`, and `commit.slint` and
  `welcome.slint` import `../../koopagit-ui-common/ui/fonts/CascadiaCode-Regular.ttf`.
  `commit.slint` is now in `koopagit-ui-commit`, and its font import is
  unchanged.
- **Each crate has its own `Palette`.** Slint's `Palette` is a built-in
  global, not a library export, so every UI crate gets its own. `KoopaWindow`
  forces the colour scheme of the dialog crate's `Palette` for the Light and
  Dark themes, but `Theme` lives in the common crate and sees only that
  crate's `Palette`, which follows the system. `Theme.dark` therefore reads
  `Theme.style` for Light and Dark, and the `Palette` only for Classic. A
  shared global must not read `Palette` for anything a forced theme changes.
- `NoticeBar` moved from `msgbox.slint` to the common crate's `notice.slint`.
  `MessageBox` stays in `koopagit-ui`.

## 2. How to measure

`scripts/rustc-peak-rss.sh` is a `RUSTC_WRAPPER`. It runs the compiler and
appends one line per compile to the file in `KOOPAGIT_RSS_LOG`: the crate name,
`test` or `lib`, the peak resident memory in MB and the wall time in seconds.
Under `cargo clippy` it measures `clippy-driver`. Give it as an absolute path,
because cargo runs it from each package's directory.

From the workspace root, with a clean target directory:

```sh
cargo clean
RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/test.log \
    cargo test --workspace --locked --no-run -j3

cargo clean -p koopagit-ui -p koopagit-ui-common -p koopagit-ui-log \
    -p koopagit-ui-commit -p koopagit-ui-refs -p koopagit-ui-refbrowse \
    -p koopagit-ui-files -p koopagit-ui-diff -p koopagit-ui-remote
RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/clippy.log \
    cargo clippy --workspace --all-targets --locked -j3 -- -D warnings

sort -t "$(printf '\t')" -k3 -n -r /tmp/test.log | head
ls -l target/debug/build/koopagit-ui*/out/*.rs
```

The generated size is the size of the crate's file in its `OUT_DIR`:
`lib.rs` (common), `log.rs` (the Log crate) or `dialogs.rs` (the other dialog
crates).

To measure `cupertino` on a machine that is not macOS, set the style in the
`build.rs` of all nine UI crates to `cupertino` for the measurement, and do not
commit the change. Clippy then reports `if_same_then_else` for the `if` in each
`build.rs`; allow it for the measurement as well. Measure the base commit on the
same machine, in a separate worktree, because memory and time depend on the OS
and the compiler. On a clean target directory, the wrapper makes
`koopagit-shell`'s integration tests fail to compile (`CARGO_BIN_EXE_koopagit-shell`
is not defined), so the Linux runs below leave that package out with
`--exclude koopagit-shell`. It has no UI code.

## 3. The measurements

Measured on 2026-12-16 on an Apple M4 Pro (14 cores, 48 GB), macOS 27.2.1,
rustc 1.99.0, with the `cupertino` style and `-j3`, from a clean target
directory. The base is commit `7c96165` (main before the split). The
generated sizes are with the `debug-info` feature, which test and clippy
builds turn on.

| Compile | Generated `.rs` | `cargo test --no-run`: peak, time | `cargo clippy`: peak, time |
|---|---|---|---|
| Base: `koopagit-ui` (all markup) | 60.2 MB | 9615 MB, 120.0 s | 8398 MB, 79.0 s |
| `koopagit-ui-common` | 1.4 MB | 477 MB, 2.6 s | 370 MB, 1.2 s |
| `koopagit-ui-log` | 11.9 MB | 2593 MB, 21.9 s | 1876 MB, 11.8 s |
| `koopagit-ui` (the rest) | 51.7 MB | 9634 MB, 89.2 s | 7255 MB, 56.3 s |
| Largest `koopagit-dialogs` compile, base | none | 2236 MB, 2.7 s (`no_help_button`) | 765 MB, 3.8 s (tests) |
| Largest `koopagit-dialogs` compile, after | none | 2409 MB, 2.1 s (`no_help_button`) | 767 MB, 3.3 s (tests) |

The whole `cargo test --no-run` took 3 min 48 s on the base and 3 min 7 s
after the split. The clippy run took 2 min 13 s and 1 min 44 s.

What the numbers show:

- The Log crate needs 2.6 GB, more than the 1.7 GB the issue's numbers
  predicted. The Log dialog alone is 11.2 MB of its 11.9 MB, so moving the
  Statistics and Notes dialogs out would not help.
- `koopagit-ui` lost 14% of its generated code. Its clippy check went down by
  the same share, from 8.4 GB to 7.3 GB, and its compile time by a quarter. Its
  test build's peak did not go down: it stays at about 9.6 GB. It needs 9.1 GB
  with `-j1` and 9.7 GB with `CARGO_INCREMENTAL=0`, so neither the job count
  nor incremental compilation explains it. Memory per MB of generated code is
  not constant: about 220 MB per MB for crates of 7 to 12 MB, and about 190 MB
  per MB at 50 MB.
- The split adds code: the shared widgets are now compiled in two crates. The
  three crates together generate 65 MB, against 60 MB before.

### After the commit and refs split (#192)

Measured on 2026-12-16 on the same machine as above (Apple M4 Pro, macOS
27.2.1, rustc 1.99.0), with the `cupertino` style and `-j3`, from a clean
target directory, on commit `03d5a7a`. The columns are the same as in the first
table. The generated sizes are with the `debug-info` feature.

| Compile | Generated `.rs` | `cargo test --no-run`: peak, time | `cargo clippy`: peak, time |
|---|---|---|---|
| `koopagit-ui-common` | 1.4 MB | 475 MB, 3.2 s | 365 MB, 1.6 s |
| `koopagit-ui-log` | 11.9 MB | 2468 MB, 31.8 s | 1876 MB, 16.3 s |
| `koopagit-ui-commit` | 7.9 MB | 1631 MB, 19.6 s | 1265 MB, 9.7 s |
| `koopagit-ui-refs` | 8.3 MB | 1592 MB, 17.7 s | 1251 MB, 10.1 s |
| `koopagit-ui` (the rest) | 39.9 MB | 7418 MB, 83.0 s | 5655 MB, 51.4 s |
| Largest `koopagit-dialogs` compile | none | 2508 MB, 3.0 s (`no_help_button`) | 770 MB, 3.8 s (tests) |

The whole `cargo test --no-run` took 3 min 21 s. The clippy run, after
`cargo clean -p` of the five UI crates, took 1 min 47 s.

- Both new crates stayed under 2 GB: `koopagit-ui-commit` needs 1.6 GB and
  `koopagit-ui-refs` 1.6 GB in the test build, and 1.3 GB each under clippy.
  That is 207 and 192 MB of memory per MB of generated code. The Log crate
  needs 208 MB per MB, and `koopagit-ui` 186 MB per MB.
- `koopagit-ui` now generates 39.9 MB, 23% less than the 51.7 MB before. Its
  test build's peak went down from 9.6 GB to 7.4 GB, and its clippy check from
  7.3 GB to 5.7 GB. The test build still needs more than the 7 GB of a hosted
  macOS runner. Parts 2 to 4 take more groups out of it.
- The split adds code again. The five crates together generate 69 MB, against
  65 MB after the Log split and 60 MB at the base, because each crate compiles
  the shared widgets it uses.
- The largest `koopagit-dialogs` compile is still a test binary that links the
  generated code, at 2.5 GB. It needed 2.4 GB before, and it still takes about
  3 seconds.
- The Log crate's numbers differ from the first table's (2468 MB and 31.8 s,
  against 2593 MB and 21.9 s). The crate is unchanged, so this is the spread
  between two runs. With `-j3`, three compiles run at the same time, so the
  time depends on what else runs.

### After the refbrowse and files split (#193)

Measured on 2026-12-16 on the same machine as above (Apple M4 Pro, macOS
27.2.1, rustc 1.99.0), with the `cupertino` style and `-j3`, from a clean
target directory, on commit `375b167`. The columns are the same as in the other
tables. The generated sizes are with the `debug-info` feature.

| Compile | Generated `.rs` | `cargo test --no-run`: peak, time | `cargo clippy`: peak, time |
|---|---|---|---|
| `koopagit-ui-common` | 1.4 MB | 475 MB, 3.1 s | 365 MB, 1.8 s |
| `koopagit-ui-log` | 11.9 MB | 2468 MB, 28.1 s | 1876 MB, 14.0 s |
| `koopagit-ui-commit` | 7.9 MB | 1632 MB, 16.9 s | 1266 MB, 9.1 s |
| `koopagit-ui-refs` | 8.3 MB | 1592 MB, 16.4 s | 1251 MB, 8.6 s |
| `koopagit-ui-refbrowse` | 7.3 MB | 1514 MB, 15.1 s | 1163 MB, 7.9 s |
| `koopagit-ui-files` | 7.8 MB | 1691 MB, 18.1 s | 1294 MB, 9.5 s |
| `koopagit-ui` (the rest) | 26.4 MB | 4703 MB, 58.1 s | 3687 MB, 30.4 s |
| Largest `koopagit-dialogs` compile | none | 2529 MB, 3.3 s (`no_help_button`) | 771 MB, 3.3 s (tests) |

The whole `cargo test --no-run` took 2 min 52 s. The clippy run, after
`cargo clean -p` of the seven UI crates, took 1 min 23 s.

- Both new crates stayed near the aim of 2 GB and 8 MB. `koopagit-ui-refbrowse`
  generates 7.3 MB and needs 1.5 GB in the test build and 1.2 GB under clippy.
  `koopagit-ui-files` generates 7.8 MB and needs 1.7 GB and 1.3 GB. That is 206
  and 216 MB of memory per MB of generated code, in the range of the other
  crates (Log 208, Commit 207, Refs 192, `koopagit-ui` 178).
- `koopagit-ui` now generates 26.4 MB, 34% less than the 39.9 MB before. Its
  test build's peak went down from 7.4 GB to 4.7 GB, and its clippy check from
  5.7 GB to 3.7 GB. Its test build is now the largest compile and it is under
  the 7 GB of a hosted macOS runner. The Log crate is next at 2.5 GB. Whether
  three compiles together stay under 7 GB is not measured here. Parts 3 and 4
  take the other groups out of `koopagit-ui`.
- The split adds code again. The seven crates together generate 71 MB, against
  69 MB after the commit and refs split, 65 MB after the Log split and 60 MB at
  the base, because each crate compiles the shared widgets it uses.
- The largest `koopagit-dialogs` compile is still a test binary that links the
  generated code, at 2.5 GB. It needed 2.5 GB before, and it still takes about
  3 seconds.
- The Log and common crates are unchanged. Their numbers differ from the
  earlier runs by a few percent in memory and by seconds in time. That is the
  spread between runs: with `-j3`, three compiles run at the same time.

### After the diff and remote split (#194)

Measured on 2026-12-16 on an AMD Ryzen 9 9950X3D (16 cores, 32 threads, 125 GB),
Ubuntu 24.04.5 on WSL2 (Linux 6.6.87.2), rustc 1.100.1, on commit `02cfd9c`.
This is not the Apple M4 Pro of the tables above, so the style of every UI
crate was set to `cupertino` for the measurement (not committed), as section 2
says. The job count was `-j3`, from a clean target directory, and the generated
sizes are with the `debug-info` feature. The base row and the other rows come
from this machine: the base is commit `b29eecf` (main before this split), built
in a separate worktree. The columns are the same as in the other tables.
`koopagit-shell` is left out of both runs (see section 2).

| Compile | Generated `.rs` | `cargo test --no-run`: peak, time | `cargo clippy`: peak, time |
|---|---|---|---|
| Base: `koopagit-ui` before this split | 26.4 MB | 4882 MB, 88.7 s | 3528 MB, 48.7 s |
| `koopagit-ui-common` | 1.4 MB | 598 MB, 4.2 s | 468 MB, 2.0 s |
| `koopagit-ui-log` | 11.9 MB | 2631 MB, 43.3 s | 1864 MB, 21.1 s |
| `koopagit-ui-commit` | 7.9 MB | 1780 MB, 25.8 s | 1302 MB, 12.6 s |
| `koopagit-ui-refs` | 8.3 MB | 1728 MB, 23.4 s | 1281 MB, 12.6 s |
| `koopagit-ui-refbrowse` | 7.3 MB | 1651 MB, 23.5 s | 1202 MB, 11.7 s |
| `koopagit-ui-files` | 7.8 MB | 1819 MB, 27.6 s | 1325 MB, 13.3 s |
| `koopagit-ui-diff` | 7.8 MB | 1816 MB, 27.6 s | 1314 MB, 13.6 s |
| `koopagit-ui-remote` | 8.4 MB | 1736 MB, 24.7 s | 1298 MB, 13.1 s |
| `koopagit-ui` (the rest) | 13.9 MB | 2654 MB, 43.9 s | 1952 MB, 23.0 s |
| Largest `koopagit-dialogs` compile, base | none | 4279 MB, 5.4 s (`no_help_button`) | 899 MB, 5.8 s (tests) |
| Largest `koopagit-dialogs` compile, after | none | 4389 MB, 4.5 s (`no_help_button`) | 906 MB, 5.8 s (tests) |

The whole `cargo test --no-run` took 4 min 17 s on the base and 4 min 15 s
after the split. The whole clippy times are not compared: both runs came after
`cargo clean -p` of the UI crates (seven on the base, nine after), but the base
target directory had only been used for the test build, so its clippy run also
checked every external dependency. The clippy columns of the table compare
the crates one by one, and those are not affected.

- Both new crates stayed near the aim of 2 GB and 8 MB. `koopagit-ui-diff`
  generates 7.8 MB and needs 1.8 GB in the test build and 1.3 GB under clippy.
  `koopagit-ui-remote` generates 8.4 MB, a little over the 8 MB aim as section
  6 expected, and needs 1.7 GB and 1.3 GB. That is 233 and 207 MB of memory per
  MB of generated code, in the range of the other crates (Log 222, Commit 226,
  Refs 209, Refbrowse 225, Files 232, `koopagit-ui` 191).
- `koopagit-ui` now generates 13.9 MB, 47% less than the 26.4 MB of the base.
  Its test build's peak went down from 4.9 GB to 2.7 GB, and its clippy check
  from 3.5 GB to 2.0 GB. The Log crate (2.6 GB) and `koopagit-ui` (2.7 GB) are
  now the largest UI crates, and `koopagit-ui` is the largest by a small margin.
  Whether three compiles together stay under 7 GB is not measured here. Part 4
  takes the last group out of `koopagit-ui`.
- The split adds code again. The nine crates together generate 74.7 MB, against
  71 MB after the refbrowse and files split (table above, on the Mac), because
  each crate compiles the shared widgets it uses. The base is 71 MB as well
  (the seven crates of the base commit, measured here).
- This machine is not the Mac of the tables above, so memory and time are
  compared only within this table. The generated sizes do not depend on the
  machine, and they can be compared with every table. The common crate needs
  598 MB here against 475 MB on the Mac, and the Log crate 2631 MB against 2468
  MB, so the Linux numbers are a little higher for the same code.
- The largest `koopagit-dialogs` compile is a test binary that links the
  generated code. On Linux it needs 4.4 GB, against 2.5 GB on the Mac, and it
  takes about 5 seconds. It needed 4.3 GB on the base, so the split did not
  change it. It is larger than the UI crates here. The number is the peak of
  the compiler and the processes it starts, so it may include the linker.
- The Log crate and the common crate are unchanged by this split. Their numbers
  on this machine match the base's (Log 2631 MB and 2630 MB, common 598 MB and
  599 MB), so the spread between two runs is small here.

## 4. Style

The generated size of each UI crate, without `debug-info`:

| Crate | `cupertino` (macOS) | `fluent` (Windows, Linux) |
|---|---|---|
| `koopagit-ui-common` | 1.41 MB | 1.44 MB |
| `koopagit-ui-log` | 11.64 MB | 8.86 MB |
| `koopagit-ui-commit` | 7.75 MB | 6.06 MB |
| `koopagit-ui-refs` | 8.07 MB | 5.90 MB |
| `koopagit-ui-refbrowse` | 7.19 MB | 6.01 MB |
| `koopagit-ui-files` | 7.67 MB | 6.08 MB |
| `koopagit-ui-diff` | 7.65 MB | 7.92 MB |
| `koopagit-ui-remote` | 8.20 MB | 6.14 MB |
| `koopagit-ui` | 13.58 MB | 12.12 MB |

Measured on 2026-12-16 after the diff and remote split (#194): `cargo check`
of the nine crates in a clean target directory, once with every `build.rs` set
to `cupertino` and once with the normal style, which is `fluent` on the Linux
machine of section 3. Before this split, `koopagit-ui` was 25.84 MB with
`cupertino` and 22.24 MB with `fluent`. Before the refbrowse and files split
(#193), it was 39.08 MB and 32.45 MB. Before the commit and refs split (#192),
it was 50.63 MB and 39.99 MB.

`fluent` makes seven of the nine crates smaller, by 11 to 27%: the Log,
Commit, Refs, Refbrowse, Files and Remote crates and `koopagit-ui`. Two are
larger: the common crate by 2% and `koopagit-ui-diff` by 4%. The viewers'
code is bigger under `fluent`; that is the measured size and it was not looked
into. The macOS runner still has the largest compiles. The numbers in this
document are for `cupertino`.

## 5. The settings that carry over

Each claim was checked again after the diff and remote split (#194), as the
spec's Verification section says.

- **`debug = false`.** The workspace `Cargo.toml` has
  `[profile.dev.package.<name>] debug = false` for `koopagit-ui`,
  `koopagit-ui-common`, `koopagit-ui-log`, `koopagit-ui-commit`,
  `koopagit-ui-refs`, `koopagit-ui-refbrowse`, `koopagit-ui-files`,
  `koopagit-ui-diff` and `koopagit-ui-remote`. In
  `cargo build --workspace -v`, the compile lines of the nine crates have no
  `-C debuginfo` flag at all. The compile line of
  `koopagit_dialogs` has `-C debuginfo=2`.
- **`debug-info` reaches every UI crate in tests.** `koopagit-dialogs` turns on
  the feature of all nine crates in its dev-dependencies, and the features of
  the eight dialog crates turn on `koopagit-ui-common/debug-info`. In
  `cargo test --workspace --no-run -v`, the compile lines of all nine crates
  have `--cfg 'feature="debug-info"'`.
- **No test harness.** Each crate has `[lib] test = false`, `doctest = false`
  and `bench = false`. In `cargo test --workspace --no-run -v`, none of the
  nine crates is compiled with `--test`. In
  `cargo clippy --workspace --all-targets -v`, each is checked once.
- **One type per shared struct and global.** In the generated `dialogs.rs` of
  `koopagit-ui-commit`, `koopagit-ui-refs`, `koopagit-ui-refbrowse`,
  `koopagit-ui-files`, `koopagit-ui-diff` and `koopagit-ui-remote` (the six
  dialog crates that #192, #193 and #194 added), `Theme`, `MenuBlock` and
  `KeyboardPrefs` appear only as `pub use koopagit_ui_common::…`, and none of
  the six files defines any of the five types the spec names. `FileRow` and
  `FileListBridge` are re-exported from `koopagit_ui_common` in the Commit,
  Files, Diff and Remote crates. The refs and refbrowse crates generate no code
  that uses them, so they neither re-export nor define them.

## 6. The recommendation

Split the rest of `koopagit-ui` into eight crates, grouped by `.slint` file as
below. Each group's generated code was made with `koopagit-ui`'s build script
from a root file that exports only that group's files, and compiled with the
same compiler flags as `koopagit-ui`, with 3 job slots and a fresh incremental
cache. That method gives 2798 MB for the Log crate, against 2593 MB under
cargo, so cargo's numbers should be a little lower.

The issue's per-dialog sizes were the starting point, but they do not add up
per crate: each crate compiles the shared widgets it uses again, so a group is
larger than the sum of its dialogs' own code. The groups' sizes were therefore
generated and measured, not added up. At the measured 220 MB of memory per MB
of generated code, plus about 0.2 GB, about 8 MB of generated code is the most
a crate can hold and stay near 2 GB; the measured peaks agree with that.

| Crate | `.slint` files | Generated (`cupertino`, `debug-info`) | Measured peak |
|---|---|---|---|
| `koopagit-ui-commit` (done) | `commit`, `rebase` | 7.9 MB | 1804 MB |
| `koopagit-ui-refs` (done) | `refs`, `reset`, `worktree` | 8.3 MB | 1705 MB |
| `koopagit-ui-refbrowse` (done) | `refbrowse`, `subupdate`, `subadd`, `subdiff` | 7.3 MB | 1677 MB |
| `koopagit-ui-files` (done) | `files`, `listprogress` | 7.8 MB | 1830 MB |
| `koopagit-ui-diff` (done) | `filediff`, `viewers` | 7.8 MB | 1899 MB |
| `koopagit-ui-remote` (done) | `sync`, `push`, `pullfetch`, `clone` | 8.4 MB | 1732 MB |
| `koopagit-ui-extras` | `extras`, `export`, `repobrowser` | 8.1 MB | 1768 MB |
| `koopagit-ui` (what stays) | `settings`, `bugtraqtest`, `revgraph`, `welcome`, `askpass`, `progress`, `msgbox`, `applypatch` | 6.9 MB | 1505 MB |
| `koopagit-ui-log` (done) | `log` | 11.9 MB | 2798 MB |

- Every new crate stays under 2 GB. The measured peak column is the
  recommendation's method. Section 3 has the numbers under cargo for the
  finished crates: `koopagit-ui-commit` 1631 MB, `koopagit-ui-refs` 1592 MB,
  `koopagit-ui-refbrowse` 1514 MB and `koopagit-ui-files` 1691 MB, all measured
  on the Mac. The Log crate stays at about 2.5 to 2.6 GB under cargo (two runs
  on the Mac). Getting it lower would mean changing `log.slint` itself. The
  numbers under cargo for the two crates of #194 are `koopagit-ui-diff`
  1816 MB and `koopagit-ui-remote` 1736 MB. They were measured on the Linux
  machine of section 3 (AMD Ryzen 9 9950X3D, Ubuntu 24.04.5 on WSL2), not on
  the Mac, where the same code needs less: the Log crate needs 2631 MB there
  against 2468 MB on the Mac. `koopagit-ui-remote` generates 8.4 MB, a little
  over the 8 MB aim, and stays under 2 GB.
- `subupdate` imports `RefCheckRow` from `refbrowse.slint`, so the two stay in
  one crate. Every group is otherwise free to change: keep each at about 8 MB
  of `cupertino` generated code or less.
- The groups generate 62.7 MB together, against 50.6 MB in one crate, because
  each crate compiles the shared widgets it uses. The total compile time stays
  about the same (the groups take 9 to 12 seconds each, against 89 seconds for
  `koopagit-ui`), and the work spreads over the runner's 3 cores.
- With `-j3`, cargo can run three of these compiles at the same time. Three of
  the largest need about 5.5 GB together, or about 6.3 GB with the Log crate.
  That fits the runner's 7 GB, but with little room.
- Each later crate follows `koopagit-ui-log`: its own `build.rs`, `links`-free
  `Cargo.toml`, `[lib] test = false`, `debug-info` that turns on
  `koopagit-ui-common/debug-info`, a `debug = false` dev profile entry, a root
  file that imports every shared global and struct from
  `"@koopagit_ui_common"`, and a dependency and re-export in
  `koopagit-dialogs`.
