# Build the offline installer from an already signed Windows release.
param(
    [Parameter(Mandatory)][string]$Archive,
    [Parameter(Mandatory)][string]$Version,
    [string]$Output = 'AltTabioSetup.exe',
    [string]$Compiler
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
if ($Version -cnotmatch '^(0|[1-9][0-9]{0,4})\.(0|[1-9][0-9]{0,4})\.(0|[1-9][0-9]{0,4})$') {
    throw 'Expected a canonical three-part release version.'
}
$zip = Get-Item -LiteralPath $Archive
$signature = Get-Item -LiteralPath "$Archive.minisig"
if ($zip.Name -cne "AltTabio-$Version-windows-x64.zip" -or $zip.Length -gt 100MB -or $signature.Length -gt 4096) {
    throw 'Unexpected release file name or size.'
}
$destination = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
if ([IO.Path]::GetFileName($destination) -cne 'AltTabioSetup.exe') {
    throw 'Name the installer AltTabioSetup.exe.'
}

# Read the shared C# verifier without executing the PowerShell installer.
$tokens = $null
$errors = $null
$scriptFile = Join-Path $root 'docs/install.ps1'
$scriptAst = [Management.Automation.Language.Parser]::ParseFile($scriptFile, [ref]$tokens, [ref]$errors)
$source = $scriptAst.EndBlock.Statements | Where-Object {
    $_ -is [Management.Automation.Language.AssignmentStatementAst] -and
    $_.Left.Extent.Text -ceq '$AltTabioVerifierSource'
}
if ($errors -or $source.Right.Expression -isnot [Management.Automation.Language.StringConstantExpressionAst]) {
    throw 'Cannot read the shared installer verifier.'
}
$key = Join-Path $root 'scripts/windows/update-signing.pub'
if (!$Compiler) {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    $Compiler = & $vswhere -latest -products '*' -requires Microsoft.Component.MSBuild -find 'MSBuild\**\Roslyn\csc.exe' |
        Select-Object -First 1
    if (!$Compiler) { throw 'Install the Visual Studio C# build tools or specify the path to Roslyn csc.exe.' }
}
$work = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $work
try {
    $verifier = Join-Path $work 'Verifier.cs'
    $versionInfo = Join-Path $work 'Version.cs'
    $setup = Join-Path $work 'AltTabioSetup.exe'
    [IO.File]::WriteAllText($verifier, $source.Right.Expression.Value)
    [IO.File]::WriteAllText($versionInfo, ('[assembly: System.Reflection.AssemblyVersion("' + $Version + '.0")]'))
    $arguments = @(
        '/nologo', '/noconfig', '/target:winexe', '/platform:anycpu', '/optimize+', '/warnaserror+', '/codepage:65001'
        '/deterministic+', '/langversion:5'
        '/reference:System.dll,System.Core.dll,System.Drawing.dll,System.Windows.Forms.dll,System.Numerics.dll,System.IO.Compression.dll'
        "/win32manifest:$root\app.manifest", "/win32icon:$root\assets\icons\azure\AltTabio-azure.ico"
        "/resource:$key,release-key", "/resource:$($zip.FullName),archive", "/resource:$($signature.FullName),signature"
        "/out:$setup", $versionInfo, $verifier, (Join-Path $PSScriptRoot 'Setup.cs')
    )
    & $Compiler @arguments
    if ($LASTEXITCODE -ne 0) { throw 'Windows setup compilation failed.' }

    # Check the actual embedded payload, including its signed release identity, before shipping.
    $assembly = [Reflection.Assembly]::Load([IO.File]::ReadAllBytes($setup))
    $installer = $assembly.GetType('Setup', $true)
    $installer::Verify()
    [IO.File]::Copy($setup, $destination, $true)
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force
}
