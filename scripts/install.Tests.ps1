# Pester tests for the pure helpers in install.ps1. Run them on Windows with
#   Invoke-Pester scripts/install.Tests.ps1
# (Pester 5.5 or later). Each helper is loaded from install.ps1 by its syntax
# tree, so the script's main part never runs.
[Diagnostics.CodeAnalysis.SuppressMessageAttribute('PSUseDeclaredVarsMoreThanAssignments', '',
    Justification = 'Find-Release reads $ReleasesUrl from the calling test block, which the analyzer cannot see.')]
param()

BeforeAll {
    $script:Path = Join-Path $PSScriptRoot '..\install.ps1'
    $ast = [Management.Automation.Language.Parser]::ParseFile($script:Path, [ref]$null, [ref]$null)
    $names = 'Get-ReleaseFromLocation', 'Get-ChecksumFor', 'Get-ForwardedArguments', 'Get-UninstallCommand',
        'Test-Archive', 'Test-Checkout', 'Get-ProgramFolders', 'Find-Release', 'Join-Arguments', 'Resolve-InstallFolder',
        'Test-SameFolder', 'Uninstall-Files', 'Get-KoopaGitFiles', 'Get-UninstallInstaller', 'Fail'
    foreach ($fn in $ast.FindAll({ $args[0] -is [Management.Automation.Language.FunctionDefinitionAst] }, $false)) {
        if ($names -contains $fn.Name) { . ([scriptblock]::Create($fn.Extent.Text)) }
    }
}

Describe 'Get-ReleaseFromLocation' {
    It 'reads the version from a tag URL' { Get-ReleaseFromLocation 'https://github.com/ClaveConsulting/koopagit/releases/tag/v0.2.0' | Should -Be '0.2.0' }
    It 'keeps a pre-release suffix' { Get-ReleaseFromLocation 'https://github.com/ClaveConsulting/koopagit/releases/tag/v0.2.0-rc.1' | Should -Be '0.2.0-rc.1' }
    It 'gives nothing for the releases page (no release yet)' { Get-ReleaseFromLocation 'https://github.com/ClaveConsulting/koopagit/releases' | Should -BeNullOrEmpty }
    It 'gives nothing for no header' { Get-ReleaseFromLocation $null | Should -BeNullOrEmpty; Get-ReleaseFromLocation '' | Should -BeNullOrEmpty }
    It 'gives nothing for a bare v' { Get-ReleaseFromLocation 'https://github.com/x/releases/tag/v' | Should -BeNullOrEmpty }
}

Describe 'Get-ChecksumFor' {
    BeforeAll { $script:Sums = @('aaaa  koopagit-0.2.0-linux-x86_64.tar.gz', 'BBBB  koopagit-0.2.0-windows-x64.zip', 'cccc *koopagit-0.2.0-macos-arm64.tar.gz') }
    It 'finds the line of the file, lower-cased' { Get-ChecksumFor $script:Sums 'koopagit-0.2.0-windows-x64.zip' | Should -Be 'bbbb' }
    It 'accepts the binary-mode star' { Get-ChecksumFor $script:Sums 'koopagit-0.2.0-macos-arm64.tar.gz' | Should -Be 'cccc' }
    It 'gives nothing for a missing file' { Get-ChecksumFor $script:Sums 'koopagit-0.2.0-windows-arm64.zip' | Should -BeNullOrEmpty }
    It 'does not match a longer name' { Get-ChecksumFor @('dddd  koopagit-0.2.0-windows-x64.zip.old') 'koopagit-0.2.0-windows-x64.zip' | Should -BeNullOrEmpty }
}

Describe 'Get-ForwardedArguments' {
    It 'passes set switches and string values, in a stable order' {
        Get-ForwardedArguments @{ Yes = [switch]$true; Dest = 'C:\Program Files\K'; Explorer = [switch]$false } | Should -Be @('-Dest', 'C:\Program Files\K', '-Yes')
    }
    It 'gives nothing for no arguments' { @(Get-ForwardedArguments @{}).Count | Should -Be 0 }
    It 'does not forward -PauseAtEnd, which the downloading process honours itself' {
        Get-ForwardedArguments @{ PauseAtEnd = [switch]$true; Yes = [switch]$true } | Should -Be @('-Yes')
    }
}

Describe 'Get-UninstallCommand' {
    BeforeAll {
        $script:SavedSystemRoot = $env:SystemRoot
        if (-not $env:SystemRoot) { $env:SystemRoot = 'C:\Windows' }
        $script:Shell = "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe"
    }
    AfterAll { $env:SystemRoot = $script:SavedSystemRoot }
    It 'runs the installed installer with -PauseAtEnd' {
        Get-UninstallCommand 'C:\Users\me\AppData\Local\Programs\KoopaGit' |
            Should -Be "`"$script:Shell`" -NoProfile -ExecutionPolicy Bypass -File `"C:\Users\me\AppData\Local\Programs\KoopaGit\install.ps1`" -Uninstall -Dest `"C:\Users\me\AppData\Local\Programs\KoopaGit`" -PauseAtEnd"
    }
    It 'uses -Yes instead when quiet' {
        Get-UninstallCommand 'C:\K' -Quiet | Should -Be "`"$script:Shell`" -NoProfile -ExecutionPolicy Bypass -File `"C:\K\install.ps1`" -Uninstall -Dest `"C:\K`" -Yes"
    }
    It 'matches the smoke job''s parse' { (Get-UninstallCommand 'C:\K' -Quiet) -match '^"([^"]+)"\s+(.*)$' | Should -BeTrue }
}

Describe 'Test-Archive and Get-ProgramFolders' {
    BeforeEach { $script:D = Join-Path ([IO.Path]::GetTempPath()) ("kgtest-" + [guid]::NewGuid()); New-Item -ItemType Directory $script:D | Out-Null }
    AfterEach { Remove-Item -Recurse -Force $script:D }
    It 'is an archive with VERSION and koopagit-proc.exe' {
        Set-Content (Join-Path $script:D 'VERSION') '0.2.0'; Set-Content (Join-Path $script:D 'koopagit-proc.exe') ''
        Test-Archive $script:D | Should -BeTrue
    }
    It 'is not an archive without VERSION' { Set-Content (Join-Path $script:D 'koopagit-proc.exe') ''; Test-Archive $script:D | Should -BeFalse }
    It 'is not an archive for no folder' { Test-Archive '' | Should -BeFalse }
    It 'takes the programs and icons from an archive folder' {
        $f = Get-ProgramFolders $script:D
        $f.Bin | Should -Be $script:D; $f.Icons | Should -Be (Join-Path $script:D 'icons')
    }
    It 'takes them from target\release and the crate in a checkout' {
        Set-Content (Join-Path $script:D 'Cargo.toml') ''; New-Item -ItemType Directory (Join-Path $script:D 'crates/koopagit-proc') | Out-Null
        $f = Get-ProgramFolders $script:D
        $f.Bin | Should -Be (Join-Path $script:D 'target\release'); $f.Icons | Should -Be (Join-Path $script:D 'crates\koopagit-explorer\icons')
    }
}

Describe 'Find-Release' {
    AfterEach { Remove-Item Env:KOOPAGIT_VERSION -ErrorAction SilentlyContinue }
    It 'takes KOOPAGIT_VERSION without asking GitHub' { $env:KOOPAGIT_VERSION = '0.3.0-rc.1'; $ReleasesUrl = 'https://invalid.invalid/releases'; Find-Release | Should -Be '0.3.0-rc.1' }
    It 'gives nothing when the request fails' { $ReleasesUrl = 'https://invalid.invalid/releases'; Find-Release | Should -BeNullOrEmpty }
}

Describe 'Join-Arguments' {
    It 'keeps a trailing backslash inside quotes' { Join-Arguments @('-Dest', 'D:\A B\') | Should -Be '-Dest "D:\A B\\"' }
    It 'leaves plain arguments alone and escapes quotes' { Join-Arguments @('-Yes', 'C:\x', 'a "b"') | Should -Be '-Yes C:\x "a \"b\""' }
}

Describe 'Resolve-InstallFolder and Test-SameFolder' {
    It 'drops a trailing separator' -Skip:($env:OS -ne 'Windows_NT') { Resolve-InstallFolder 'D:\Apps\KoopaGit\' | Should -Be 'D:\Apps\KoopaGit' }
    It 'keeps the root of a drive' -Skip:($env:OS -ne 'Windows_NT') { Resolve-InstallFolder 'D:\' | Should -Be 'D:\' }
    It 'makes a relative folder absolute' { Resolve-InstallFolder 'kg' | Should -Be (Join-Path ([IO.Directory]::GetCurrentDirectory()) 'kg') }
    It 'compares folders ignoring case and a trailing backslash' {
        Test-SameFolder 'C:\Apps\KoopaGit\' 'c:\apps\koopagit' | Should -BeTrue
        Test-SameFolder 'C:\Apps\KoopaGit' 'C:\Apps\KoopaGit2' | Should -BeFalse
        Test-SameFolder '' 'C:\Apps' | Should -BeFalse
    }
}

Describe 'Uninstall-Files' {
    BeforeAll {
        $script:Binaries = 'koopagit-proc.exe', 'koopagit-merge.exe', 'koopagit-askpass.exe', 'koopagit_explorer.dll'
        $script:OverlayIcons = 'Modified', 'Normal'
        function Unregister-Explorer { $false }
        function Restart-Explorer { }
        function Unregister-Installation($scope) { $script:Unregistered += "$scope" }
        function Ok { }
        function Warn { }
        function Info { }
        # Captured before any mock exists, so the default mock below does not call itself.
        $script:RealRemoveItem = Get-Command Remove-Item -CommandType Cmdlet
    }
    BeforeEach {
        $script:Unregistered = @()
        $script:D = Join-Path ([IO.Path]::GetTempPath()) ("kgun-" + [guid]::NewGuid())
        New-Item -ItemType Directory (Join-Path $script:D 'icons') | Out-Null
        foreach ($f in $script:Binaries + 'koopagit.cmd', 'install.ps1', 'icons/ModifiedIcon.ico') { Set-Content (Join-Path $script:D $f) 'x' }
    }
    AfterEach { if (Test-Path $script:D) { Remove-Item -Recurse -Force $script:D } }
    It 'removes everything, then the machine entry, when nothing is locked' {
        Uninstall-Files $script:D
        Test-Path $script:D | Should -BeFalse
        $script:Unregistered | Should -Be @('machine')
    }
    It 'keeps the installer and the entry when a program cannot be removed' {
        # Pester 6 does not pass unmatched calls through, so the default mock calls the real command.
        Mock Remove-Item { & $script:RealRemoveItem @PesterBoundParameters }
        Mock Remove-Item -ParameterFilter { "$LiteralPath" -like '*koopagit-proc.exe' } { throw 'in use' }
        Mock Rename-Item { throw 'in use' }
        Uninstall-Files $script:D
        Test-Path (Join-Path $script:D 'install.ps1') | Should -BeTrue
        Test-Path (Join-Path $script:D 'koopagit-merge.exe') | Should -BeFalse
        $script:Unregistered | Should -BeNullOrEmpty
    }
}

Describe 'Get-UninstallInstaller' {
    BeforeEach {
        $root = Join-Path ([IO.Path]::GetTempPath()) ("kgui-" + [guid]::NewGuid())
        $script:Dest = Join-Path $root 'dest'
        $script:Src = Join-Path $root 'src'
        New-Item -ItemType Directory $script:Dest, $script:Src | Out-Null
        $script:Root = $root
    }
    AfterEach { Remove-Item -Recurse -Force $script:Root }
    It 'returns the path of this run when it has one, even when both other files exist' {
        Set-Content (Join-Path $script:Dest 'install.ps1') 'x'; Set-Content (Join-Path $script:Src 'install.ps1') 'x'
        Get-UninstallInstaller 'C:\run\install.ps1' $script:Dest $script:Src | Should -Be 'C:\run\install.ps1'
    }
    It 'returns the installed installer when it exists, even when the checkout has one' {
        Set-Content (Join-Path $script:Dest 'install.ps1') 'x'; Set-Content (Join-Path $script:Src 'install.ps1') 'x'
        Get-UninstallInstaller '' $script:Dest $script:Src | Should -Be (Join-Path $script:Dest 'install.ps1')
    }
    It 'returns the checkout''s installer when only that exists' {
        Set-Content (Join-Path $script:Src 'install.ps1') 'x'
        Get-UninstallInstaller $null $script:Dest $script:Src | Should -Be (Join-Path $script:Src 'install.ps1')
    }
    It 'stops with a message that says what to do when there is no installer file' {
        $dest = $script:Dest
        { Get-UninstallInstaller '' $dest $script:Src } | Should -Throw -ExpectedMessage "*$dest*as administrator*-File install.ps1 -Uninstall*"
    }
}
