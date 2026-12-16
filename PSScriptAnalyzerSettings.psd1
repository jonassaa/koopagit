# Settings for `Invoke-ScriptAnalyzer -Settings PSScriptAnalyzerSettings.psd1` on
# install.ps1 and scripts/install.Tests.ps1.
# Only Error and Warning findings count. The rules below are excluded because
# they are about the style of the setup wizard, not about faults.
@{
    Severity     = @('Error', 'Warning')
    ExcludeRules = @(
        # The wizard draws its screens on the console on purpose.
        'PSAvoidUsingWriteHost',
        # The short helper names (Pass, Bad, Need, Is-Missing) keep the check
        # code readable, and nothing imports them.
        'PSUseApprovedVerbs',
        'PSUseSingularNouns',
        # The wizard asks before each change itself.
        'PSUseShouldProcessForStateChangingFunctions'
    )
}
