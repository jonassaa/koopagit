# install.ps1: review follow-ups and its helper tests in CI

Issue: #161

## Goal

The three minor findings from the final review of Task 5 of
`docs/superpowers/plans/2026-12-11-releases-prebuilt-binaries-from-a-releas.md` (#75, merged in
0a2fab2) are fixed:

1. `install.ps1 -PauseAtEnd` waits for Enter once, also when it downloads a release.
2. An uninstall that needs administrator rights, run under `irm | iex` with no installer file to
   start elevated, stops before it removes anything and says how to uninstall instead.
3. `install.ps1`'s pure helpers have Pester tests, and the `powershell` CI job runs them after
   PSScriptAnalyzer. A failing test fails the job.

`install.ps1` stays ASCII with CRLF line endings (`.gitattributes`), runs under Windows
PowerShell 5.1, and PSScriptAnalyzer with `PSScriptAnalyzerSettings.psd1` finds nothing in it.

## Changes

### Fix 1: `-PauseAtEnd` waits once

Today a run that downloads a release (`Install-Downloaded`) starts the archive's `install.ps1`
with this run's arguments, built by `Get-ForwardedArguments $PSBoundParametersAtStart`. They
include `-PauseAtEnd`. The archive's installer waits for Enter, and then the downloading process
waits again at the end of the script.

`Get-ForwardedArguments` leaves out `PauseAtEnd`, with a comment: the downloading process waits
itself, after the archive's installer has exited, so it also waits when the download fails.
`Get-ForwardedArguments` has no other caller, so nothing else changes. The comment above the
function says that `-PauseAtEnd` is not forwarded.

### Fix 2: an uninstall with no installer to elevate stops first

Today, under `irm | iex` there is no `$PSCommandPath`. When the uninstall needs administrator
rights and the process is not elevated, `Invoke-Elevated` copies `Get-InstallerPath` to `%TEMP%`
to run it elevated. When neither `<dest>\install.ps1` nor the checkout's `install.ps1` exists,
`Copy-Item` fails with "Cannot find path ...". By then the current user's Explorer registration
has already been removed.

The change:

- **A new pure helper, `Get-UninstallInstaller([string]$commandPath, [string]$dest, [string]$src)`.**
  It returns the installer file an elevated uninstall runs, in this order: `$commandPath` when it
  is set; `<dest>\install.ps1` when that file exists; `<src>\install.ps1` when that file exists.
  When none applies, it calls `Fail` with the message below.
- **`Get-InstallerPath` uses it for an uninstall.** Its first line becomes
  `if ($Uninstall) { return Get-UninstallInstaller $PSCommandPath $script:Dest $script:Src }`.
  For an install it is unchanged: `$PSCommandPath`, else `<src>\install.ps1`.
- **`Invoke-Uninstall` checks before it removes anything.** The `$needAdmin` expression moves up,
  from after `Show-Screen 2` to just after the "KoopaGit is not installed" return, before the
  list of what will be removed and the **Remove KoopaGit** menu. Nothing between the old and the
  new place changes what it reads: removing the current user's Explorer registration touches
  neither the machine registration, the Add/Remove Programs entries nor `<dest>`. Right after it:
  `if ($needAdmin -and -not (Test-Admin)) { $null = Get-UninstallInstaller $PSCommandPath $script:Dest $script:Src }`.
  When it fails, the main `catch` prints `error: <message>`, the exit code is 1, and
  `-PauseAtEnd` still waits.
- `Invoke-Elevated` does not change. Its `Copy-Item` now always finds the file.

The message (ASCII, one line, `<dest>` filled in):

> KoopaGit in `<dest>` can only be removed with administrator rights, and this run has no
> installer file to start as administrator. Open PowerShell as administrator and run the same
> command again, or download install.ps1 and run: powershell -ExecutionPolicy Bypass -File
> install.ps1 -Uninstall

Decision 2 says why it does not send the person to `<dest>\install.ps1` or to Settings > Apps.

### Fix 3: Pester tests in CI

- **`scripts/install.Tests.ps1`**, a new file, ASCII and CRLF like every `*.ps1`. It starts from
  the scratch file in the issue, with these changes:
  - The path line is `$script:Path = Join-Path $PSScriptRoot '..\install.ps1'`.
  - It loads each named function from `install.ps1` by its AST, as the scratch file does, so the
    script's main part never runs. The list of names adds `Get-UninstallInstaller` and `Fail`.
  - The two `Find-Release` tests that ask github.com (cli/cli, octocat/Hello-World) are dropped
    (Decision 3). The tests for `KOOPAGIT_VERSION` and for a failing request
    (`https://invalid.invalid/releases`) stay.
  - The `Resolve-InstallFolder` tests use Windows paths: `D:\Apps\KoopaGit\` gives
    `D:\Apps\KoopaGit`, `D:\` stays `D:\`, and a relative folder becomes absolute. The two
    drive-letter cases carry `-Skip:($env:OS -ne 'Windows_NT')`, so the file still runs with
    pwsh on macOS and Linux.
  - The `Get-UninstallCommand` tests set `$env:SystemRoot` only when it is empty, and put it back
    in `AfterAll`, so a Windows run keeps its own value.
  - **Fix 1:** a `Get-ForwardedArguments` test passes
    `@{ PauseAtEnd = [switch]$true; Yes = [switch]$true }` and gets `@('-Yes')`.
  - **Fix 2:** a `Describe 'Get-UninstallInstaller'` block with temporary folders for `<dest>` and
    `<src>`:
    - It returns `$commandPath` when it is set, even when both other files exist.
    - It returns `<dest>\install.ps1` when that exists, even when `<src>\install.ps1` exists too.
    - It returns `<src>\install.ps1` when only that exists.
    - With no `$commandPath` and neither file, it throws. The message holds `<dest>`, `as
      administrator` and `-File install.ps1 -Uninstall`.
  - The tests pass on Pester 5.5 and later, including Pester 6. The `Uninstall-Files` test keeps
    its default `Remove-Item` mock that calls the real command, which both versions need.
- **`.github/workflows/ci.yml`**: see Workflow files below.
- **`PSScriptAnalyzerSettings.psd1`**: the first comment line names both files the settings are
  used for. The rules do not change.
- **`CONTRIBUTING.md`**: the **Windows installer** entry names the analyzer run on both files and
  the Pester command:
  `Invoke-Pester scripts/install.Tests.ps1` (Pester 5.5 or later, on Windows).
- **PSScriptAnalyzer on the test file.** The analyzer runs on `scripts/install.Tests.ps1` with the
  same settings and must find nothing. Findings are fixed in the code where that is possible: the
  stub functions take only the parameters they use (for example `function Ok { }` and
  `function Unregister-Installation($scope) { ... }`). Where a finding comes only from Pester's
  scoping (a variable set in one block and read in another, such as `$ReleasesUrl` read by
  `Find-Release`), the file suppresses that one rule with a
  `[Diagnostics.CodeAnalysis.SuppressMessageAttribute('<rule>', '', Justification = '<why>')]`
  on a `param()` block at its top. It suppresses no other rule.

### `CHANGELOG.md`

Under `## [Unreleased]`, a `### Fixed` section with two entries:

- `install.ps1 -PauseAtEnd` waits for Enter once when it downloads a release, not twice.
- An uninstall run with `irm | iex` that needs administrator rights and finds no installer file
  stops before it removes anything, and says how to uninstall instead.

### Left alone

- `docs/divergences.md`: none of this differs from TortoiseGit.
- `install.sh` and the release workflow's smoke tests.
- Running the tests under Windows PowerShell 5.1 as well (Decision 4).

## Verification

- The contract's `verify` command passes (no Rust changes).
- On Windows with pwsh 7 and Pester 5.5 or later, `Invoke-Pester scripts/install.Tests.ps1`
  passes every test.
- `Invoke-ScriptAnalyzer -Settings PSScriptAnalyzerSettings.psd1` finds nothing in
  `install.ps1` and in `scripts/install.Tests.ps1`.
- `install.ps1` and `scripts/install.Tests.ps1` hold only ASCII bytes, and `git ls-files --eol`
  shows `w/crlf` for both.
- Each new test fails before its fix: the `PauseAtEnd` test without the change to
  `Get-ForwardedArguments`, and the `Get-UninstallInstaller` tests without the helper.
- Where no Windows machine is at hand, the build session runs the tests with pwsh on macOS. The
  drive-letter cases are then skipped, and the pull request's CI run is the Windows check.

## Workflow files

`.github/workflows/ci.yml` changes in two places:

- **The `changes` job.** The case that sets `scripts=true` becomes
  `*.sh | *.ps1 | PSScriptAnalyzerSettings.psd1) scripts=true ;;`, so a change to
  `scripts/install.Tests.ps1` runs the `powershell` job. `*.ps1` covers `install.ps1` as before.
- **The `powershell` job.** The PSScriptAnalyzer step analyzes `install.ps1` and
  `scripts/install.Tests.ps1`, prints every finding, and fails when either file has one. A new
  step, **Pester**, follows it, before the Rust toolchain and the installer check:

  ```yaml
      - name: Pester
        run: |
          if (-not (Get-Module -ListAvailable Pester | Where-Object Version -ge '5.5.0')) {
            Install-Module Pester -MinimumVersion 5.5.0 -Scope CurrentUser -Force -SkipPublisherCheck
          }
          Import-Module Pester -MinimumVersion 5.5.0
          $config = New-PesterConfiguration
          $config.Run.Path = 'scripts/install.Tests.ps1'
          $config.Run.Exit = $true
          $config.Output.Verbosity = 'Detailed'
          Invoke-Pester -Configuration $config
  ```

  `Run.Exit` makes a failing test end the step with a non-zero exit code.

GitHub refuses breeze's push of changes to files under `.github/workflows/`. A person pushes the
branch and lands it after the build.

## To-dos

- **Push the branch and merge it.** After the build, push
  `breeze/161-install-ps1-review-follow-ups-and-its-he` to GitHub and merge its pull request
  yourself, since breeze cannot push a change to `.github/workflows/ci.yml`. Who: the item's
  owner. When: before the merge. Until then, none of the three fixes reaches `main`.

## Decisions

### Decision 1: Where is `PauseAtEnd` left out?

- **In `Get-ForwardedArguments`.** Its only caller is `Install-Downloaded`, and a Pester test can
  check it directly.
- **In `Install-Downloaded`, on a copy of `$PSBoundParametersAtStart`.** Keeps the helper
  general, but the rule then sits in code the tests cannot run.

**Recommended:** in `Get-ForwardedArguments`.
**Chosen:** in `Get-ForwardedArguments`.
**Why:** the helper exists only to build the archive installer's arguments, and putting the rule
there makes Fix 1 testable as a pure helper, as the issue asks.

### Decision 2: What does the message tell the person to do?

- **Run `<dest>\install.ps1 -Uninstall`, or uninstall from Settings > Apps**, as the issue
  words it.
- **Run the same command from PowerShell opened as administrator, or download install.ps1 and run
  it as a file with `-Uninstall`.**

**Recommended:** run it as administrator, or run a downloaded `install.ps1` as a file.
**Chosen:** run it as administrator, or run a downloaded `install.ps1` as a file.
**Why:** the message shows only when `<dest>\install.ps1` does not exist. Settings > Apps runs
that same missing file (`Get-UninstallCommand`). Both of the issue's suggestions would then fail.
An elevated run does the uninstall inline and needs no file, and a downloaded file has a
`$PSCommandPath` to start elevated.

### Decision 3: Do the `Find-Release` tests that ask github.com stay?

- **Drop the two that ask github.com.** Keep the `KOOPAGIT_VERSION` test and the failing-request
  test, which need no network.
- **Keep them.** They check the real redirect, but they depend on two third-party repositories
  keeping their releases as they are, and on CI's network.

**Recommended:** drop them.
**Chosen:** drop them.
**Why:** `Get-ReleaseFromLocation` already has tests for every form of the `Location` header, and
a test that fails when cli/cli or octocat change their releases would fail CI for a reason
unrelated to the pull request.

### Decision 4: Which PowerShell runs the tests in CI?

- **pwsh 7 only**, the shell the `powershell` job already uses.
- **pwsh 7 and Windows PowerShell 5.1.** Catches a 5.1-only difference in a helper, but 5.1 ships
  Pester 3.4, so the job must install Pester 5 for it as well, with the NuGet provider first.

**Recommended:** pwsh 7 only.
**Chosen:** pwsh 7 only.
**Why:** the helpers under test use only APIs that behave the same in both, and the issue asks
for one Pester run after PSScriptAnalyzer. A second run doubles the job's setup for no finding
seen so far.

### Decision 5: Where does the check of Fix 2 run?

- **Before the "Remove KoopaGit" menu**, as soon as `Invoke-Uninstall` knows it needs
  administrator rights.
- **Just before `Invoke-Elevated`**, after the person has confirmed and after the current user's
  Explorer registration is removed.

**Recommended:** before the menu.
**Chosen:** before the menu.
**Why:** the issue asks that it stops before it removes anything, and asking the person to confirm
a removal that cannot run would waste their choice.
