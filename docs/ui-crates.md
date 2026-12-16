# The UI crates

The dialogs' Slint markup is compiled to Rust in ten crates, so that no single
compile needs too much memory. The hosted macOS runners have 3 cores and 7 GB
of memory, and one compile of all the markup needed 9.6 GB.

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
| `koopagit-ui-extras` | `extras.slint`, `export.slint` and `repobrowser.slint`: the Export, Format Patch, Repository Browser, SVN DCommit, SVN Ignore, Send Mail, Commit Is On Refs, First Start and About dialogs. |
| `koopagit-ui` | `settings.slint`, `bugtraqtest.slint`, `revgraph.slint`, `welcome.slint`, `askpass.slint`, `progress.slint`, `msgbox.slint` and `applypatch.slint`: the Settings, Bugtraq Regex Tester, Revision Graph, Welcome, Ask Pass, Progress, Message Box and Apply Patch dialogs. |

`koopagit-dialogs` depends on all ten and re-exports them (`pub use
koopagit_ui::*;` and so on), so its code reaches every type as `crate::X`.
Every dialog crate depends only on `koopagit-ui-common`, so cargo can compile
all nine dialog crates in parallel (with `-j3`, three at a time).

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
  make the compiler use the library's types. The root file is `dialogs.slint`
  in `koopagit-ui` and in the seven dialog crates `koopagit-ui-commit`,
  `koopagit-ui-refs`, `koopagit-ui-refbrowse`, `koopagit-ui-files`,
  `koopagit-ui-diff`, `koopagit-ui-remote` and `koopagit-ui-extras`, and
  `log.slint` in `koopagit-ui-log`. When the root file imports from
  `"@koopagit_ui_common"`, every global and struct the library exports is
  matched by name in the whole compile. The crate then generates no code for
  it, and its generated code uses `koopagit_ui_common::FileRow`,
  `koopagit_ui_common::Theme` and so on. A crate whose root file does not
  import from the library gets its own copy of each type. Slint reports no
  error for that: the duplicate shows up later, as a type mismatch in
  `koopagit-dialogs`. `koopagit-ui`'s `dialogs.slint` therefore imports every
  shared global and struct by name, even where its dialogs do not use them
  itself, and so does the root file of every dialog crate.
- **Widgets are compiled once per crate.** Components are not shared as Rust
  types. Each crate compiles the widgets it uses (`FileList`, `DiffPaneView`,
  `KoopaWindow`, …) from the library's `.slint` source. The common crate also
  generates code for every widget its entry file exports, because library mode
  keeps every exported component. That costs 1.4 MB of generated code, and it
  compiles in under 3 seconds.
- The feature is experimental in Slint, and a Slint update can change or
  remove it. Check the build on each Slint update. The settings in section 5
  are the ones to look at first.

### Details

- **`KeyMenu` is not exported by the library.** It inherits `PopupWindow`, and
  library mode makes every exported widget a top-level component, which a
  `PopupWindow` cannot be ("PopupWindow cannot be the top level"). Its four
  users import it from
  `"../../koopagit-ui-common/ui/remote_widgets.slint"`: `rebase.slint` in
  `koopagit-ui-commit`, `subdiff.slint` in `koopagit-ui-refbrowse`,
  `filediff.slint` in `koopagit-ui-diff` and `sync.slint` in
  `koopagit-ui-remote`. The path is the same in every crate, because they all
  sit beside each other under `crates/`. No user of `KeyMenu` is in
  `koopagit-ui` or `koopagit-ui-extras`. This gives no second `Theme` type: the
  compiler loads each file once and matches every library global by name in the
  whole compile.
- **Images and the font** are referred to across crates by a relative path.
  `extras.slint` (in `koopagit-ui-extras`) and `welcome.slint` (in
  `koopagit-ui`) use `@image-url("../../koopagit-ui-common/ui/images/…")`, and
  `commit.slint` (in `koopagit-ui-commit`) and `welcome.slint` import
  `../../koopagit-ui-common/ui/fonts/CascadiaCode-Regular.ttf`.
- **Each crate has its own `Palette`.** Slint's `Palette` is a built-in
  global, not a library export, so every UI crate gets its own. `KoopaWindow`
  forces the colour scheme of the dialog crate's `Palette` for the Light and
  Dark themes, but `Theme` lives in the common crate and sees only that
  crate's `Palette`, which follows the system. `Theme.dark` therefore reads
  `Theme.style` for Light and Dark, and the `Palette` only for Classic. A
  shared global must not read `Palette` for anything a forced theme changes.
- `NoticeBar` is in the common crate's `notice.slint`. `MessageBox` is in
  `msgbox.slint`, in `koopagit-ui`.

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
    -p koopagit-ui-files -p koopagit-ui-diff -p koopagit-ui-remote \
    -p koopagit-ui-extras
RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/clippy.log \
    cargo clippy --workspace --all-targets --locked -j3 -- -D warnings

cargo clean
RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/release.log \
    cargo build --release --locked -j3 -p koopagit-shell -p koopagit-proc \
    -p koopagit-merge -p koopagit-askpass

sort -t "$(printf '\t')" -k3 -n -r /tmp/test.log | head
ls -l target/debug/build/koopagit-ui*/out/*.rs
```

The release build is the build of `scripts/package-release.sh` for the host's
target, without `--target`. Time the whole command with `time`. The generated
size is the size of the crate's file in its `OUT_DIR`: `lib.rs` (common),
`log.rs` (the Log crate) or `dialogs.rs` (the other dialog crates). Take it
after the test build, which has `debug-info` on.

The wrapper gives the peak of one compile. What has to fit the 7 GB of a runner
is what the compiles, the build scripts and the linker need together, so the
whole build's peak is measured by a loop that is not committed. Once a second
it adds up the resident memory of every process descended from the `cargo`
process and keeps the highest sum:

```sh
# $cargo_pid is the pid of the running cargo process; RSS is in KB.
while kill -0 "$cargo_pid" 2>/dev/null; do
    ps -axo pid=,ppid=,rss= | awk -v root="$cargo_pid" '
        { parent[$1] = $2; rss[$1] = $3; ids[NR] = $1 }
        END {
            for (i in ids) {
                for (q = ids[i]; q != "" && q > 1; q = parent[q])
                    if (q == root) { sum += rss[ids[i]]; break }
            }
            print sum + 0
        }'
    sleep 1
done | sort -n | tail -n 1
```

For the release build, `cargo build --release --timings` writes a report to
`target/cargo-timings/` that gives the start and the end of each compile, which
shows what runs at the same time. The wrapper's log gives the time and the
peak memory of each compile, and the loop above gives the whole build's peak.
Run the build under that loop, as one command that starts cargo in the
background.

A one-second sample can miss a short spike. The large compiles last tens of
seconds, so it does not miss them. Resident memory counts a page shared by two
processes twice.

To measure `cupertino` on a machine that is not macOS, set the style in the
`build.rs` of all ten UI crates to `cupertino` for the measurement, and do not
commit the change. Clippy then reports `if_same_then_else` for the `if` in each
`build.rs`; allow it for the measurement as well. Measure the base commit on the
same machine, in a separate worktree, because memory and time depend on the OS
and the compiler. On a clean target directory on Linux, the wrapper makes
`koopagit-shell`'s integration tests fail to compile
(`CARGO_BIN_EXE_koopagit-shell` is not defined), so the Linux runs leave that
package out with `--exclude koopagit-shell`. It has no UI code.

## 3. The measurements

Measured on 2026-12-16 on an Apple M4 Pro (14 cores, 48 GB), macOS 27.2.1,
rustc 1.99.0, on commit `75d4f9d`, with the `cupertino` style and `-j3`, from a
clean target directory. The base is commit `7c96165` (main before the split),
built in a separate worktree on the same machine. The generated sizes are with
the `debug-info` feature, which test and clippy builds turn on.

### The ten UI crates

| Compile | Generated `.rs` | `cargo test --no-run`: peak, time | `cargo clippy`: peak, time |
|---|---|---|---|
| Base: `koopagit-ui` before the split (all markup) | 60.2 MB | 11237 MB, 105.6 s | 8398 MB, 68.2 s |
| `koopagit-ui-common` | 1.4 MB | 475 MB, 2.8 s | 366 MB, 1.4 s |
| `koopagit-ui-log` | 11.9 MB | 2468 MB, 25.4 s | 1877 MB, 12.2 s |
| `koopagit-ui-commit` | 7.9 MB | 1630 MB, 15.6 s | 1266 MB, 7.5 s |
| `koopagit-ui-refs` | 8.3 MB | 1592 MB, 14.4 s | 1252 MB, 7.6 s |
| `koopagit-ui-refbrowse` | 7.3 MB | 1513 MB, 13.8 s | 1163 MB, 6.8 s |
| `koopagit-ui-files` | 7.8 MB | 1689 MB, 16.4 s | 1295 MB, 7.8 s |
| `koopagit-ui-diff` | 7.8 MB | 1674 MB, 16.2 s | 1284 MB, 7.6 s |
| `koopagit-ui-remote` | 8.4 MB | 1609 MB, 14.7 s | 1269 MB, 7.7 s |
| `koopagit-ui-extras` | 8.1 MB | 1596 MB, 14.7 s | 1233 MB, 7.3 s |
| `koopagit-ui` (what stays) | 7.0 MB | 1403 MB, 12.1 s | 1098 MB, 6.4 s |
| Largest `koopagit-dialogs` compile, base | none | 2232 MB, 2.8 s (`no_help_button`) | 765 MB, 3.3 s (tests) |
| Largest `koopagit-dialogs` compile, after | none | 2655 MB, 2.2 s (`no_help_button`) | 774 MB, 3.3 s (tests) |

The whole `cargo test --no-run` took 3 min 33 s on the base and 2 min 34 s
after the split. The whole clippy run took 1 min 59 s on the base and 1 min
14 s after it. Both clippy runs came after the test build and after `cargo
clean -p` of the UI crates (one on the base, ten after), so both also checked
the external dependencies.

The whole build's peak memory, summed over every process of the build (section
2), for the test build: 12153 MB on the base and 5411 MB after the split. For
the clippy run it was 8358 MB and 3977 MB.

The sizes in the table are rounded to 0.1 MB. The totals in the text come from
the exact sizes, so a sum of the rounded column can differ from them by 0.1 MB.

What the numbers show:

- **Each UI crate stays at or under about 2 GB** in the test build, except the
  Log crate. Eight of the nine dialog crates need 1.4 to 1.7 GB:
  `koopagit-ui-extras` needs 1.6 GB and `koopagit-ui` (what stays) 1.4 GB. The
  Log crate needs 2.5 GB. The Log dialog alone is 11.2 MB of its 11.9 MB, so
  moving the Statistics and Notes dialogs out would not help. Under clippy
  every crate except the Log crate needs 1.3 GB or less, and the Log crate 1.9
  GB.
- **The memory per MB of generated code is in a narrow range**: 192 to 216 MB
  per MB for the nine dialog crates. `koopagit-ui-extras` needs 197 MB per MB
  and `koopagit-ui` 202 MB per MB. The base needed 187 MB per MB.
- **The ten crates generate 75.9 MB together, against 60.2 MB at the base**
  (26% more), because each crate compiles the shared widgets it uses. The nine
  dialog crates generate 74.4 MB of that, and the common crate 1.4 MB. The
  total compile time still went down, because the work spreads over the cores.
- **Three compiles together fit the 7 GB of a hosted macOS runner.** The
  whole test build peaked at 5.4 GB with `-j3`, and the base needed 12.2 GB.
  The margin is about 1.6 GB.
- The largest single compile is not a UI crate. It is `no_help_button`, a test
  binary of `koopagit-dialogs` that links all the generated code, at 2.7 GB.
  It grew from 2.2 GB on the base, because the binary now links ten crates'
  code. It takes about 2 seconds. The Log crate is the largest UI crate, at
  2.5 GB.
- The base's `koopagit-ui` needed 11.2 GB here. An earlier run of the base on
  the same Mac measured 9.6 GB (section 7). A second run here measured 11.2 GB
  again (11228 MB, 208 s for the whole build), and the generated code is the
  same size. The cause of the difference was not looked into. Against either
  number, the largest UI compile fell by more than 7 GB.

### The release build

`cargo build --release --locked -j3 -p koopagit-shell -p koopagit-proc -p
koopagit-merge -p koopagit-askpass`, from a clean target directory, with the
wrapper's peak and time for each compile. The release build's generated code is
without `debug-info`, so its sizes are the ones of section 4.

| Compile | Before: peak, time | After: peak, time |
|---|---|---|
| `koopagit-ui-common` | none | 499 MB, 7.0 s |
| `koopagit-ui-log` | none | 2703 MB, 78.7 s |
| `koopagit-ui-commit` | none | 1784 MB, 47.3 s |
| `koopagit-ui-refs` | none | 1734 MB, 42.4 s |
| `koopagit-ui-refbrowse` | none | 1640 MB, 44.6 s |
| `koopagit-ui-files` | none | 1871 MB, 52.7 s |
| `koopagit-ui-diff` | none | 1994 MB, 39.6 s |
| `koopagit-ui-remote` | none | 1765 MB, 44.6 s |
| `koopagit-ui-extras` | none | 1745 MB, 47.4 s |
| `koopagit-ui` | 12185 MB, 236.8 s | 1561 MB, 35.6 s |
| `koopagit-dialogs` | 981 MB, 50.2 s | 1022 MB, 31.5 s |
| Largest other compile (`i_slint_compiler`) | 942 MB, 8.6 s | 952 MB, 7.5 s |

The whole `cargo build --release` took 6 min 19 s on the base and 5 min 1 s
after the split. Its whole peak memory was 12954 MB on the base and 5922 MB
after.

The Release workflow's macOS arm64 job (3 cores, 7 GB) took 37 minutes before
the split, 16.5 minutes of it in `koopagit-ui` (run 49779665505).

- The one `koopagit-ui` compile, which was 237 s of the 379 s on the base, is
  now ten compiles of 7 to 79 s each, and the longest is the Log crate. The
  whole build is 78 s shorter on this Mac, which has 14 cores. The runner has 3,
  so its time after the split is not measured here. It needs a run of the
  Release workflow.
- Every release compile needs 2.7 GB or less, and the whole build peaked at 5.9
  GB with `-j3`. That fits the 7 GB of the runner, with about 1.1 GB to spare.
  The base needed 13.0 GB at its peak, which is more than the runner has.
- A release compile needs about 10% more memory than the same crate's test
  build (5 to 19%, and 19% for `koopagit-ui-diff`).
- Of the UI crates, the release build is the heaviest for the Log crate
  (2.7 GB) and `koopagit-ui-diff` (2.0 GB).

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
| `koopagit-ui-extras` | 7.92 MB | 7.23 MB |
| `koopagit-ui` | 6.80 MB | 6.19 MB |

Measured on 2026-12-16 after the extras split (#195): `cargo check` of the ten
crates in a clean target directory, once with the normal style, which is
`cupertino` on the Mac of section 3, and once with every `build.rs` set to
`fluent` (not committed). The generated size does not depend on the machine.
Before this split, `koopagit-ui` was 13.58 MB with `cupertino` and 12.12 MB
with `fluent`. Before the diff and remote split (#194), it was 25.84 MB and
22.24 MB. Before the refbrowse and files split (#193), it was 39.08 MB and
32.45 MB. Before the commit and refs split (#192), it was 50.63 MB and
39.99 MB.

`fluent` makes eight of the ten crates smaller, by 9 to 27%: the Log, Commit,
Refs, Refbrowse, Files, Remote and Extras crates and `koopagit-ui`. Two are
larger: the common crate by 2% and `koopagit-ui-diff` by 4%. The viewers' code
is bigger under `fluent`; that is the measured size and it was not looked
into. The macOS runner still has the largest compiles. The numbers in this
document are for `cupertino`.

## 5. The settings that carry over

Each claim was checked again after the extras split (#195), as the spec's
Verification section says.

- **`debug = false`.** The workspace `Cargo.toml` has
  `[profile.dev.package.<name>] debug = false` for `koopagit-ui`,
  `koopagit-ui-common`, `koopagit-ui-log`, `koopagit-ui-commit`,
  `koopagit-ui-refs`, `koopagit-ui-refbrowse`, `koopagit-ui-files`,
  `koopagit-ui-diff`, `koopagit-ui-remote` and `koopagit-ui-extras`. In
  `cargo build --workspace -v`, the compile lines of the ten crates have no
  `-C debuginfo` flag at all. The compile line of `koopagit_dialogs` has
  `-C debuginfo=2`.
- **`debug-info` reaches every UI crate in tests.** `koopagit-dialogs` turns on
  the feature of all ten crates in its dev-dependencies, and the features of
  the nine dialog crates turn on `koopagit-ui-common/debug-info`. In
  `cargo test --workspace --no-run -v`, the compile lines of all ten crates
  have `--cfg 'feature="debug-info"'`.
- **No test harness.** Each crate has `[lib] test = false`, `doctest = false`
  and `bench = false`. In `cargo test --workspace --no-run -v`, none of the
  ten crates is compiled with `--test`. In
  `cargo clippy --workspace --all-targets -v`, each is checked once.
- **One type per shared struct and global.** In the generated `dialogs.rs` of
  `koopagit-ui` and of the seven dialog crates `koopagit-ui-commit`,
  `koopagit-ui-refs`, `koopagit-ui-refbrowse`, `koopagit-ui-files`,
  `koopagit-ui-diff`, `koopagit-ui-remote` and `koopagit-ui-extras`, `Theme`,
  `MenuBlock` and `KeyboardPrefs` appear only as `pub use
  koopagit_ui_common::…`, and none of the eight files defines any of the five
  types the spec names (`FileRow`, `MenuBlock`, `Theme`, `FileListBridge` and
  `KeyboardPrefs`). `FileRow` and `FileListBridge` are re-exported from
  `koopagit_ui_common` in the Commit, Files, Diff and Remote crates. The refs,
  refbrowse and extras crates and `koopagit-ui` generate no code that uses
  them, so they neither re-export nor define them.

## 6. The split

The split followed this plan: take the rest of `koopagit-ui` out into eight
crates, grouped by `.slint` file as below, and keep each group near 8 MB of
generated code. Each group's generated code was first made with `koopagit-ui`'s
build script from a root file that exports only that group's files, and
compiled with the same compiler flags as `koopagit-ui`, with 3 job slots and a
fresh incremental cache. That is the "predicted" columns. The "cargo" columns
are the finished crates, from section 3.

| Crate | `.slint` files | Predicted: generated, peak | Cargo: generated, test build peak |
|---|---|---|---|
| `koopagit-ui-log` | `log` | 11.9 MB, 2798 MB | 11.9 MB, 2468 MB |
| `koopagit-ui-commit` | `commit`, `rebase` | 7.9 MB, 1804 MB | 7.9 MB, 1630 MB |
| `koopagit-ui-refs` | `refs`, `reset`, `worktree` | 8.3 MB, 1705 MB | 8.3 MB, 1592 MB |
| `koopagit-ui-refbrowse` | `refbrowse`, `subupdate`, `subadd`, `subdiff` | 7.3 MB, 1677 MB | 7.3 MB, 1513 MB |
| `koopagit-ui-files` | `files`, `listprogress` | 7.8 MB, 1830 MB | 7.8 MB, 1689 MB |
| `koopagit-ui-diff` | `filediff`, `viewers` | 7.8 MB, 1899 MB | 7.8 MB, 1674 MB |
| `koopagit-ui-remote` | `sync`, `push`, `pullfetch`, `clone` | 8.4 MB, 1732 MB | 8.4 MB, 1609 MB |
| `koopagit-ui-extras` | `extras`, `export`, `repobrowser` | 8.1 MB, 1768 MB | 8.1 MB, 1596 MB |
| `koopagit-ui` | `settings`, `bugtraqtest`, `revgraph`, `welcome`, `askpass`, `progress`, `msgbox`, `applypatch` | 6.9 MB, 1505 MB | 7.0 MB, 1403 MB |

- **Memory.** The prediction said cargo's numbers would be a little lower than
  the method's, because the method gave 2798 MB for the Log crate against 2593
  MB under cargo. They were: every crate needs 7 to 12% less than predicted.
  Every new crate stays under 2 GB. The Log crate stays at about 2.5 GB on
  this Mac, and at 2.6 GB on the Linux machine of #194. The Log dialog alone is
  11.2 MB of the crate's 11.9 MB, so getting it lower would mean changing
  `log.slint` itself.
- **Generated code.** The issue's per-dialog sizes did not add up per crate:
  each crate compiles the shared widgets it uses again, so a group is larger
  than the sum of its dialogs' own code. The groups' sizes were generated and
  measured for that reason, and they were right: the nine dialog crates
  generate 74.4 MB under cargo, and the predicted sizes add up to 74.4 MB. That
  is 24% more than the 60.2 MB of one crate, and 75.9 MB with the common crate.
- **Compile time.** The total time stays about the same or lower, and the work
  spreads over the cores: the dialog crates take 12 to 25 seconds each in the
  test build, against 106 seconds for the base `koopagit-ui`.
- **Three compiles at a time.** With `-j3`, cargo runs three of these compiles
  together. Three of the largest were predicted to need about 5.5 GB, or about
  6.3 GB with the Log crate. The whole build's measured peak is 5.4 GB for the
  test build and 5.9 GB for the release build (section 3), so it fits the
  runner's 7 GB.
- **`subupdate` imports `RefCheckRow` from `refbrowse.slint`**, so the two stay
  in one crate.

### Adding a dialog

- Keep each crate at about 8 MB of `cupertino` generated code or less.
- Keep `subupdate` and `refbrowse` in one crate.
- A new UI crate follows `koopagit-ui-log` and `koopagit-ui-extras`. It has:
  - its own `build.rs`, and no `links` key in its `Cargo.toml`;
  - `[lib]` with `test = false`, `doctest = false` and `bench = false`;
  - a `debug-info` feature that turns on `koopagit-ui-common/debug-info`;
  - a `[profile.dev.package.<name>] debug = false` entry in the workspace
    `Cargo.toml`;
  - a root file that imports every shared global and struct from
    `"@koopagit_ui_common"`;
  - a dependency, a dev-dependency feature (`features = ["debug-info"]`) and
    a `pub use` re-export in `koopagit-dialogs`.
- Measure it as section 2 says, and check the claims of section 5.

## 7. Measurements during the split

These are earlier runs, one for each part of the split, on the machines each
names. Section 3 has the final numbers. They are kept because they explain why
the groups look as they do: the memory per MB of generated code, and the spread
between two runs of the same code.

### After the Log split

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
target directory, on commit `03d5a7a`. The columns are the same as in the table
after the Log split. The generated sizes are with the `debug-info` feature.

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
- The Log crate's numbers differ from the table after the Log split (2468 MB and 31.8 s,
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

## 8. The release profile

The release build of `koopagit-dialogs` and of the programs that link it was
reported as slow (issue #196). This section records where the time and the
memory of the release build go, which profile settings were tried, and why the
profile stays as it is. The workspace has no `[profile.release]` section: every
crate builds at `opt-level = 3` with 16 code units.

The owner's direction was that memory matters more than time, and that the
optimisation level stays. So no setting was changed. What the tables show is
that no setting at `opt-level = 3` lowers the memory of the release build.
What holds the memory down is the size of each UI crate's generated code, which
is what the split of sections 1 to 6 did.

### What made the release build slow

Measured on a machine with 16 cores, 125 GB and the `fluent` style: an AMD
Ryzen 9 9950X3D, Ubuntu 24.04.5 on WSL2, rustc 1.100.1, on commit `459bc45`,
with `-j3`. The command is the one of `scripts/package-release.sh` for the host
(section 2), with `--timings`.

- The whole clean build took 416 s. The ten UI crates ran between 171 s and 398 s
  on the clock, and added up to 517 s of compiler time. Each spends 75 to 80% of
  its time in code generation. A phase profile of `koopagit-ui-remote`
  (`-Z time-passes`) shows 27.3 s in all: about 11 s in the front end, 5.3 s in
  LLVM's optimisation passes and 10.4 s in the ThinLTO step that joins the 16
  code units.
- **`koopagit-dialogs` is not the slow compile.** It took 33 s. It starts at
  380 s, while the last UI crates still compile, because cargo starts a crate
  when the metadata of its dependencies is ready, before their code generation
  ends. Only 19 s of the build came after the last UI crate.
- The four programs take 0.6 to 2.7 s each. Making a program link fewer dialogs
  would save at most that.
- **This explains the 13 minutes in the issue.** Run 49779665505 of the
  Release workflow was before the split. Cargo prints "Compiling
  koopagit-dialogs" while the rest of `koopagit-ui` is still compiling, so the
  span from that line to "Finished" held that compile as well.

### Where the memory goes

- The whole build's peak, summed over every process under `cargo` once a
  second (section 2), was 5075 MB on that machine. The runner has 7 GB. The
  largest single compile was the Log crate at 2.2 GB, then `koopagit-ui-diff`
  at 1.9 GB. `koopagit-dialogs` needed 1.2 GB.
- In the phase profile of `koopagit-ui-remote` the memory is already 1.5 GB
  when code generation starts, and the peak of the compile is 1.47 GB. The peak
  is the front end of rustc working on the generated code (type checking, MIR
  and monomorphisation), not LLVM. The same holds for the other UI crates,
  whose peak does not change with the settings below.

### The settings tried

These runs are from the same machine and commit as above. Each rebuilds only
the KoopaGit crates (the ten UI crates, `koopagit-dialogs` and the programs),
with the external crates already built, so their wall times are not the time of
a whole build. The setting was given on the command line, with
`--config profile.release.package.<name>.<key>=<value>`, for the ten UI crates,
and for `koopagit-dialogs` too where the row says so. The date is 2026-12-16.

| Setting | Applied to | Wall time | UI crates' compile time, added up | Largest UI compile's peak | `koopagit-dialogs` |
|---|---|---|---|---|---|
| Today: `opt-level = 3`, 16 code units | none | 206.7 s | 517 s | 2236 MB | 32.4 s |
| `opt-level = 2` | UI and dialogs | 211.8 s | 486 s | 2218 MB | 32.2 s |
| `opt-level = 1` | UI and dialogs | 179.5 s | 445 s | 2184 MB | 38.2 s |
| `opt-level = "s"` | UI and dialogs | 166.6 s | 417 s | 2180 MB | 28.5 s |
| `opt-level = 3`, `codegen-units = 1` | UI and dialogs | 201.9 s | 441 s | 2751 MB | 55.7 s |
| `opt-level = "s"`, `codegen-units = 1` | UI and dialogs | 146.0 s | 333 s | 2665 MB | 35.8 s |
| `opt-level = 0` | UI and dialogs | 67.4 s | 149 s | 2025 MB | 7.1 s |

At `opt-level = 3`, with the code units of the UI crates changed. The first row
is a clean build. The other rows rebuild only the ten UI crates,
`koopagit-dialogs` and the programs.

| `codegen-units` for the UI crates | Whole build's peak | Largest UI compile's peak | Wall time of the rebuild |
|---|---|---|---|
| 16 (today) | 5075 MB | 2216 MB | 415.8 s (clean build) |
| 4 | 4832 MB | 2223 MB | 196.1 s |
| 64 | 4749 MB | 2310 MB | 207.0 s |
| 256 | 4770 MB | 2219 MB | 209.8 s |

One more run was a clean build with `lto = "off"` for the whole release profile
and `opt-level = "s"` on the UI crates. It took 308 s against 417 s, and the
largest UI compile needed 2169 MB.

What the tables show:

- **No setting lowers the memory of the largest compile by more than 3%**,
  except `opt-level = 0` (9% less) and `codegen-units = 1`, which raises it by
  about 20%. The memory is in the front end, so the optimisation level and the
  code units do not reach it.
- Changing the code units at `opt-level = 3` moves the whole build's peak by 5
  to 6%. The largest compile does not change, so this is the spread between
  runs, not a lever.
- The optimisation level mostly changes time. `"s"` saves about 20% of the UI
  crates' compile time and `opt-level = 0` about 70%.
- What does lower memory is less generated code in one crate. The split took
  the whole release build's peak from 12954 MB to 5922 MB (section 3).

### What was changed

Nothing in the profile. For each setting, why it stays out:

- **`opt-level` below 3.** The owner keeps the level. It changes time and not
  memory.
- **One code unit.** The largest compile needs about 20% more memory.
- **Other code unit counts.** The largest compile stays at 2.2 to 2.3 GB.
- **`lto = "off"`.** It changes the external crates as well, and it makes
  `koopagit-proc` 13% larger.
- **Settings for `koopagit-dialogs`.** It takes about 33 s, and it overlaps the
  UI crates.
- **Splitting `koopagit-dialogs`, or linking fewer dialogs per program.** This
  would save at most the 19 s after the last UI crate, and under 3 s per
  program. It would not lower the peak, which the Log crate sets.

### Before and after

Because nothing changed, there is one table: the release build of the
unchanged workspace, measured again for this record. It is the build of
section 2, from a clean target directory with `-j3`, with the wrapper and
`--timings`, run twice. The machine is an Apple M4 Pro (14 cores, 48 GB), macOS
27.2.1, rustc 1.99.0, with the `cupertino` style. It was measured on 2026-12-16
on the finished branch, which equals commit `459bc45` in everything but the new
documents. This is not the machine of the settings tables, so the two sets of
numbers are not compared with each other.

| Compile | Run 1: peak, time | Run 2: peak, time |
|---|---|---|
| `koopagit-ui-common` | 498 MB, 14.5 s | 479 MB, 8.7 s |
| `koopagit-ui-log` | 2703 MB, 102.2 s | 2703 MB, 88.9 s |
| `koopagit-ui-commit` | 1784 MB, 62.1 s | 1785 MB, 60.0 s |
| `koopagit-ui-refs` | 1732 MB, 53.9 s | 1734 MB, 53.1 s |
| `koopagit-ui-refbrowse` | 1633 MB, 77.2 s | 1644 MB, 55.7 s |
| `koopagit-ui-files` | 1866 MB, 87.5 s | 1866 MB, 66.5 s |
| `koopagit-ui-diff` | 1843 MB, 67.1 s | 1845 MB, 65.7 s |
| `koopagit-ui-remote` | 1772 MB, 77.1 s | 1764 MB, 56.0 s |
| `koopagit-ui-extras` | 1739 MB, 62.1 s | 1744 MB, 59.0 s |
| `koopagit-ui` | 1590 MB, 35.0 s | 1580 MB, 44.2 s |
| `koopagit-dialogs` | 1024 MB, 32.1 s | 1043 MB, 37.7 s |
| `koopagit-proc` | 844 MB, 2.0 s | 851 MB, 1.8 s |
| `koopagit-merge` | 652 MB, 0.9 s | 647 MB, 0.8 s |
| `koopagit-askpass` | 632 MB, 0.6 s | 634 MB, 0.4 s |
| `koopagit-shell`, the library (it has no dialogs) | 202 MB, 4.1 s | 202 MB, 2.5 s |
| `koopagit-shell`, the program | 148 MB, 0.5 s | 146 MB, 0.4 s |
| Largest other compile (`i_slint_compiler`) | 951 MB, 8.8 s | 951 MB, 9.0 s |

| The whole build | Run 1 | Run 2 |
|---|---|---|
| Wall time of the command | 8 min 17 s (497 s) | 6 min 13 s (373 s) |
| Peak memory, summed over every process under `cargo` | 5952 MB | 6113 MB |
| The ten UI crates' compile time, added up | 639 s | 558 s |
| `koopagit-dialogs` starts | 461 s | 332 s |
| The last UI crate ends | 483 s | 359 s |
| The build ends | 496 s | 372 s |
| Time after the last UI crate | 12 s | 13 s |

The compile times come from the wrapper and the start and end times from the
`--timings` report. The sizes are rounded to 1 MB and 0.1 s.

What the numbers show, against the findings above:

- **`koopagit-dialogs` is not the slow compile here either.** It takes 32 to
  38 s, and it starts 22 to 27 s before the last UI crate ends. Only 12 to 13 s
  of the build come after that crate (19 s on the machine of the settings
  tables). Each of the four programs takes 2.1 s or less to compile and link.
- **The ten UI crates are the cost.** They add up to 558 to 639 s of compiler
  time, which is more than the 517 s of the other machine for the same code,
  and each takes 9 to 102 s.
- **The Log crate is the largest compile.** It needs 2703 MB in both runs, and
  then `koopagit-ui-files` needs 1866 MB and `koopagit-ui-diff` 1845 MB.
  `koopagit-dialogs` needs about 1.0 GB. On the other machine the Log crate needed
  2.2 GB, `koopagit-ui-diff` 1.9 GB and `koopagit-dialogs` 1.2 GB. The Log
  crate is the largest on both machines. The sizes and the order below it differ.
- **The whole build peaks at 5.9 to 6.1 GB with `-j3`**, which fits the 7 GB of
  the runner with 0.9 to 1.1 GB to spare. The release build of section 3 peaked
  at 5922 MB on the same Mac, so the three numbers agree within 4%.
- **The two runs differ by 124 s in wall time**, and 81 s of compiler time of
  the UI crates, with the same code and almost the same memory. The cause was
  not looked into. A time measured once is a rough number. A memory number is
  steady: the largest compile did not change between the runs.

### What would lower memory

Only a smaller Log crate. It is the largest compile in every run, and its peak
does not change with any setting. The Log dialog is 11.2 MB of the crate's 11.9
MB of generated code, so a change would have to be to `log.slint` itself:
splitting the dialog or simplifying its markup. That is a design change to a
dialog that users see, so it needs its own item. The whole build peaks at 5.1
to 6.1 GB on the machines measured, under the 7 GB of the runner.
