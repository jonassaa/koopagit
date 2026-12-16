# install.ps1 review follow-ups and Pester tests in CI: task plan

## Goal

Fix the three minor findings from the Task 5 review of install.ps1 (#75) and run its helper tests in CI.

## Spec

`docs/superpowers/specs/2026-12-16-install-ps1-review-follow-ups-and-its-he-design.md`. The plan cites its sections.

## Drift

None found. `install.ps1` matches the spec's account of `Get-ForwardedArguments`, `Get-InstallerPath`, `Invoke-Elevated` and `Invoke-Uninstall`. The CI `scripts=true` case and the `powershell` job read as the spec says. The tool environment has pwsh 7, Pester 5.9.2 and PSScriptAnalyzer 1.25.0 on macOS, so the Windows-only cases are skipped locally.

## Global constraints

- `install.ps1` and `scripts/install.Tests.ps1` hold ASCII bytes only and use CRLF line endings (`.gitattributes`). Edit them in a way that keeps CRLF, and check with `git ls-files --eol`.
- `install.ps1` runs under Windows PowerShell 5.1.
- `Invoke-ScriptAnalyzer -Settings PSScriptAnalyzerSettings.psd1` finds nothing in either file.
- Tests pass on Pester 5.5 and later. The `Uninstall-Files` test keeps its default `Remove-Item` mock that calls the real command.
- `PSScriptAnalyzerSettings.psd1` rules do not change. The test file suppresses at most the rules that only Pester scoping triggers, each with a justification.
- The message of Fix 2 is one ASCII line with `<dest>` filled in, exactly as the spec words it.
- `docs/divergences.md`, `install.sh` and the release workflow's smoke tests are left alone.

## File list

- `scripts/install.Tests.ps1` (new): Pester tests for the pure helpers, loaded from `install.ps1` by AST.
- `install.ps1`: `Get-ForwardedArguments` leaves out `PauseAtEnd`. New `Get-UninstallInstaller`. `Get-InstallerPath` and `Invoke-Uninstall` use it.
- `.github/workflows/ci.yml`: the `changes` job case, the analyzer step on both files, and a new Pester step.
- `PSScriptAnalyzerSettings.psd1`: the first comment line names both files.
- `CONTRIBUTING.md`: the **Windows installer** entry names both analyzer runs and the Pester command.
- `CHANGELOG.md`: two `### Fixed` entries under `## [Unreleased]`.

## Tasks

### Task 1: the Pester test file and Fix 1, `-PauseAtEnd` waits once

Deliverable: `scripts/install.Tests.ps1` with the scratch tests adapted as the spec's Fix 3 says, plus a failing then passing `Get-ForwardedArguments` test for `PauseAtEnd`.
Spec sections: Fix 1; Fix 3 (test file, analyzer findings in the test file).
Files: `scripts/install.Tests.ps1`, `install.ps1`.
Produces: the test file, which Task 2 extends. `Get-ForwardedArguments` no longer returns `-PauseAtEnd`.

### Task 2: Fix 2, an uninstall with no installer to elevate stops first

Deliverable: `Get-UninstallInstaller` and its four tests, used by `Get-InstallerPath` and by `Invoke-Uninstall` before the removal menu.
Spec sections: Fix 2; Decision 2 and Decision 5. The test list of Fix 3 names the `Get-UninstallInstaller` block.
Files: `install.ps1`, `scripts/install.Tests.ps1`.
Produces: `Get-UninstallInstaller(commandPath, dest, src)` returns the installer path or calls `Fail`. The test file also loads `Fail`.

### Task 3: CI, settings, contributing guide and changelog

Deliverable: the `powershell` job analyzes both files and runs Pester. A change to the test file runs the job. Docs and changelog are updated.
Spec sections: Workflow files; Fix 3 (settings, CONTRIBUTING); `CHANGELOG.md`; To-dos.
Files: `.github/workflows/ci.yml`, `PSScriptAnalyzerSettings.psd1`, `CONTRIBUTING.md`, `CHANGELOG.md`.
Produces: nothing for later tasks. The To-do (a person pushes the branch, as breeze cannot push workflow changes) goes into the outcome.

## Spec walk

Goal 1 and Fix 1: Task 1. Goal 2 and Fix 2: Task 2. Goal 3, Fix 3, Workflow files and CHANGELOG: Tasks 1 to 3. Verification: the final `verify` run, pwsh runs of Pester and the analyzer, and the ASCII and CRLF check. To-dos: the outcome.
