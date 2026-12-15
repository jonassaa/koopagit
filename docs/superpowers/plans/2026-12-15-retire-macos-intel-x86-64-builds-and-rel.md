# Retire macOS Intel (x86_64) builds and releases: task plan

## Goal

Stop building, packaging and publishing the `macos-x86_64` release, and make an Intel Mac build KoopaGit from source.

## Spec

`docs/superpowers/specs/2026-12-15-retire-macos-intel-x86-64-builds-and-rel-design.md`. This plan cites its sections and does not restate them.

## Drift

None. `install.sh`, `scripts/package-release.sh`, `README.md`, `CHANGELOG.md` and `.github/workflows/release.yml` match the spec's description. The spec says the README status note is about line 14, and it is at lines 14 to 17. The `<platform>` list is at line 122.

## Global constraints

- Intel Macs build from source for every version, including one named by `KOOPAGIT_VERSION` (Decision 1).
- The installer in a `macos-arm64` archive stops on an Intel Mac with the message from the spec, and installs nothing (Decision 2).
- The `die` message starts with a lower case word and has no final full stop.
- The fallback text is exactly "No prebuilt KoopaGit for macOS on Intel".
- `integrations/macos/build.sh`, the Rust crates, `install.ps1`, `docs/divergences.md`, the `[0.1.0]` changelog entry and `docs/superpowers/` history stay as they are.
- `shellcheck` must pass on `install.sh` and `scripts/package-release.sh`.
- The to-do about pushing the branch goes into the outcome, because GitHub refuses a push of a workflow change from breeze.

## File list

- `install.sh`: add the Apple silicon helper, make the macOS archive choice return a fallback on Intel, and guard the archive installer.
- `scripts/package-release.sh`: drop the `macos-x86_64` platform from the comment, the usage line and the platform case.
- `.github/workflows/release.yml`: drop the `macos-x86_64` entry and its comment from the build matrix.
- `README.md`: three text changes that say Intel Macs build from source.
- `CHANGELOG.md`: a `### Removed` section under `## [Unreleased]`.

## Tasks

### Task 1: Retire the macOS Intel release

Deliverable: no `macos-x86_64` build or archive remains, and the installer builds from source on an Intel Mac. This implements the spec's sections `install.sh`, `scripts/package-release.sh`, `README.md`, `CHANGELOG.md`, `Workflow files` and `Verification`.

Files: all five files in the file list.

Test first: with a fake `sysctl` that prints 0 for `hw.optional.arm64`, `sh install.sh --check` in an empty folder must report the build-from-source method with the reason "no prebuilt KoopaGit for macOS on Intel". It fails on the current tree. A second check adds a `VERSION` file and an empty `KoopaGit.app` folder, and must stop with the Apple silicon message. Both checks run by hand as the spec's Verification section says, and again with the real `sysctl` to confirm that Apple silicon still reports `macos-arm64`.

Interfaces produced: the shell function `is_apple_silicon`, which later code may call. Nothing else is exported.

The tasks end with the contract's `verify` and `shellcheck` on the two scripts.
