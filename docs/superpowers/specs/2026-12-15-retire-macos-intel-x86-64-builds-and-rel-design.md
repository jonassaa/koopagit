# Retire macOS Intel (x86_64) builds and releases

Issue: #182

## Goal

KoopaGit no longer builds, packages or publishes a macOS Intel release (`macos-x86_64`,
`x86_64-apple-darwin`). Apple silicon (`macos-arm64`) is the only prebuilt macOS release.

On an Intel Mac, `install.sh` no longer looks for a `macos-x86_64` archive. It builds KoopaGit from
source and prints one line that says why, as it already does for Linux on ARM64. `koopagit update`
runs the same installer, so it follows without a change in the Rust code. The README says that
Intel Macs build from source.

Building from source on an Intel Mac keeps working: `integrations/macos/build.sh` still accepts
`KOOPAGIT_TARGET=x86_64-apple-darwin` and still defaults to the Mac's own architecture.

## Changes

### `install.sh`

1. Add a helper beside `find_archive_platform()`:

   ```sh
   # Whether this Mac has Apple silicon; also true under Rosetta.
   is_apple_silicon() { [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; }
   ```

2. In `find_archive_platform()`, the macOS branch becomes:

   ```sh
   if [ "$os" = macos ]; then
       if is_apple_silicon; then
           archive_platform=macos-arm64
           return 0
       fi
       fallback="No prebuilt KoopaGit for macOS on Intel"
       return 1
   fi
   ```

   `pick_method()` already turns this into a build from source. `source_reason` becomes
   "no prebuilt KoopaGit for macOS on Intel", `--check` reports it as the install method, and an
   install prints "No prebuilt KoopaGit for macOS on Intel; building from source." This holds for
   every version, including one named by `KOOPAGIT_VERSION` (Decision 1).

3. In `pick_method()`, an archive on an Intel Mac stops before anything is installed (Decision 2).
   The first branch becomes:

   ```sh
   if is_archive; then
       if [ "$os" = macos ] && ! is_apple_silicon; then
           die "this archive is for Macs with Apple silicon. On an Intel Mac, run the installer from the README, which builds KoopaGit from source"
       fi
       method=archive release=$(cat "$here/VERSION")
   ```

   The wording follows the `die` messages beside it: lower case first word, no final full stop.

The source-build path on macOS needs no change. It is the path a source checkout and
`--from-source` already take on a Mac: the checks ask for the Xcode command-line tools and Rust,
and `install_macos()` runs `integrations/macos/install.sh`, which builds `KoopaGit.app` for the
Mac's own architecture. With `--update` on an Intel Mac that has a prebuilt 0.1.0 or 0.2.0 install,
the same `install_macos()` replaces the app in the same folder, and the `koopagit` command in
`~/.local/bin` keeps pointing into it.

### `scripts/package-release.sh`

- Remove the `macos-x86_64)` case from the platform `case`.
- The header comment says: `<platform> is windows-x64, macos-arm64 or linux-x86_64. Each is built
  on its own system; on Windows the script runs ...` (the rest of the sentence stays). Drop the
  parenthesis "(macos-x86_64 on any Mac)".
- The usage line becomes `usage: $0 windows-x64|macos-arm64|linux-x86_64 [<output folder>]`.

The `macos-*)` patterns further down stay: they still match `macos-arm64`.

### `README.md`

- The status note (about line 14): "Prebuilt releases are published for Windows x64, macOS on Apple
  silicon and Linux x86_64; the installer downloads the latest one. Other platforms, Intel Macs
  among them, build from source."
- The list of machines no release fits (about line 45): "Windows on ARM64, macOS on Intel, Linux on
  ARM64, Linux with a glibc older than 2.35 or musl, or no release published yet."
- The `<platform>` list (about line 122): "The `<platform>` is `windows-x64`, `macos-arm64` (Apple
  silicon) or `linux-x86_64`. Intel Macs have no archive: the installer builds KoopaGit from source
  on them." The rest of the paragraph stays.

### `CHANGELOG.md`

Add a `### Removed` section under `## [Unreleased]`, after `### Added`:

```markdown
### Removed

- The prebuilt release for macOS on Intel (`macos-x86_64`). On an Intel Mac,
  the installer and `koopagit update` build KoopaGit from source. The
  releases already published keep their Intel archives.
```

The `[0.1.0]` entry, which names Intel, is history and stays as it is.

### Left alone

- `integrations/macos/build.sh`: building from source on an Intel Mac needs its
  `x86_64-apple-darwin` support.
- The Rust crates. A search for `macos-`, `apple-darwin` and `archive_platform` under `crates/`
  finds nothing: `koopagit update` runs `install.sh` and decides nothing about platforms itself.
- `install.ps1`, which is Windows only.
- `docs/divergences.md`: this is not a difference from TortoiseGit.
- Every file under `docs/superpowers/`.
- The archives of releases 0.1.0 and 0.2.0 on the Releases page.

## Verification

- `shellcheck install.sh scripts/package-release.sh` passes, as the CI `shell` job runs it on every tracked `*.sh` file.
- The contract's `verify` command passes. No Rust file changes, so it passes as before.
- **The Intel fallback, by hand on any Mac.** Copy `install.sh` into an empty temporary folder, put
  a fake `sysctl` first on `PATH` that prints `0` for `-n hw.optional.arm64` and runs the real
  `/usr/sbin/sysctl` otherwise, and run `sh install.sh --check` from that folder. It reports the
  build-from-source method with the reason "no prebuilt KoopaGit for macOS on Intel". Without the
  fake `sysctl`, on Apple silicon, it reports the prebuilt `macos-arm64` method as before.
- **The archive guard, by hand.** In the same folder, add a `VERSION` file and an empty
  `KoopaGit.app` folder. With the fake `sysctl`, `sh install.sh --check` stops with the Apple
  silicon message and installs nothing. Without it, it reports the archive method.

## Workflow files

- `.github/workflows/release.yml`: remove the `macos-x86_64` entry from the `build` job's matrix
  (`platform: macos-x86_64`, `os: macos-latest`, `target: x86_64-apple-darwin`) and the comment
  line above it, "Cross-compiled on the arm64 runner: GitHub is retiring its Intel macOS runners."
  The `smoke` matrix already covers only `linux-x86_64`, `macos-arm64` and Windows, so it stays.

GitHub refuses breeze's push of a change to a workflow file. A person pushes this branch and lands
it after the build.

## To-dos

- **Push the branch and merge it.** Push `breeze/182-retire-macos-intel-x86-64-builds-and-rel`
  to GitHub with credentials that may change workflow files, then merge the pull request. Who: the
  item's owner. When: before the merge. Until it is done, nothing of this item reaches `main`, and
  the next release still builds and publishes a `macos-x86_64` archive.

## Decisions

### Decision 1: What does `install.sh` do on an Intel Mac when the release asked for has an Intel archive?

- **Build from source for every version.** One rule: an Intel Mac never downloads an archive.
- **Download the Intel archive for 0.1.0 and 0.2.0.** `KOOPAGIT_VERSION=0.2.0` on an Intel Mac
  would still install the old archive, at the cost of a version list kept in the installer.

**Recommended:** build from source for every version.
**Chosen:** build from source for every version.
**Why:** the issue asks for Intel Macs to build from source, and only someone who pins an old
version would gain from the exception. The installer would carry that list for good.

### Decision 2: What does the installer inside a `macos-arm64` archive do on an Intel Mac?

- **Stop with a message.** Nothing is installed, and the message says to run the installer from
  the README, which builds from source.
- **Fall back to a build from source.** The archive's installer would clone `main` and build it,
  which may be a different version from the archive the person downloaded.
- **Leave it as it is.** The installer installs Apple silicon programs that do not start on an
  Intel Mac.

**Recommended:** stop with a message.
**Chosen:** stop with a message.
**Why:** with the Intel archive gone, `macos-arm64` is the only macOS download, so a person with an
Intel Mac is more likely to pick it. Installing programs that cannot start is the worst outcome,
and quietly building a different version from the one downloaded is surprising.

### Decision 3: Where does the change get recorded for users?

- **A `### Removed` entry under `## [Unreleased]` in `CHANGELOG.md`.** The release notes are built
  from the changelog, so the next release says it.
- **Only the README.** Users who read the release notes would not learn of it.

**Recommended:** a `### Removed` entry.
**Chosen:** a `### Removed` entry.
**Why:** dropping a platform is a change users must hear about, and Keep a Changelog, which the
changelog follows, has a `Removed` heading for it.
