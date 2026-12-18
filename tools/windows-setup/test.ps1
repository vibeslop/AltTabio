# Exercise the packaging and runtime verifier offline with a disposable signing key.
param([Parameter(Mandatory)][string]$SigningTool, [string]$Compiler)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$work = Join-Path ([IO.Path]::GetTempPath()) ('AltTabio setup ' + [guid]::NewGuid().ToString('N'))
$archive = Join-Path $work 'AltTabio-9.0.0-windows-x64.zip'
$installer = Join-Path $work 'AltTabioSetup.exe'
$build = Join-Path $work 'tools/windows-setup/build.ps1'

function Assert-Rejected([string]$Reason, [string]$Path = $archive, [string]$Version = '9.0.0') {
    try {
        & $build -Archive $Path -Version $Version -Output $installer -Compiler $Compiler
    }
    catch {
        if ($_.Exception.GetBaseException() -isnot [IO.InvalidDataException]) { throw }
        if (Test-Path -LiteralPath $installer) { throw "Wrote setup despite $Reason." }
        return
    }
    throw "Accepted $Reason."
}

try {
    foreach ($dir in 'tools/windows-setup', 'assets/icons/azure', 'docs', 'scripts/windows', 'payload') {
        $null = New-Item -ItemType Directory -Path (Join-Path $work $dir) -Force
    }
    foreach ($file in 'app.manifest', 'assets/icons/azure/AltTabio-azure.ico', 'docs/install.ps1',
                       'tools/windows-setup/Setup.cs', 'tools/windows-setup/build.ps1') {
        Copy-Item -LiteralPath (Join-Path $root $file) -Destination (Join-Path $work $file)
    }
    # Inert data only. The setup process itself never runs on the developer's computer.
    foreach ($file in 'AltTabio.exe', 'LICENSE', 'THIRD_PARTY_LICENSES.md') {
        [IO.File]::WriteAllText((Join-Path $work "payload/$file"), $file)
    }
    Compress-Archive -Path "$work/payload/*" -DestinationPath $archive
    & $SigningTool fixtures $archive 9.0.0 $work
    if ($LASTEXITCODE -ne 0) { throw 'Could not sign the test archive.' }
    Copy-Item "$work/fixture.pub" "$work/scripts/windows/update-signing.pub"
    Copy-Item "$work/valid.minisig" "$archive.minisig"
    & $build -Archive $archive -Version '9.0.0' -Output $installer -Compiler $Compiler
    if ((Get-Item $installer).VersionInfo.ProductVersion -cne '9.0.0.0') { throw 'Wrong setup version.' }
    $hash = (Get-FileHash $installer).Hash
    Remove-Item -LiteralPath $installer
    & $build -Archive $archive -Version '9.0.0' -Output $installer -Compiler $Compiler
    if ((Get-FileHash $installer).Hash -cne $hash) { throw 'Identical inputs produced different installers.' }
    Remove-Item -LiteralPath $installer

    $other = Join-Path $work 'AltTabio-9.0.1-windows-x64.zip'
    Copy-Item $archive $other
    Copy-Item "$archive.minisig" "$other.minisig"
    Assert-Rejected 'another release identity' $other '9.0.1'

    Copy-Item "$work/wrong-key.minisig" "$archive.minisig" -Force
    Assert-Rejected 'another signing key'
    Copy-Item "$work/valid.minisig" "$archive.minisig" -Force
    $bytes = [IO.File]::ReadAllBytes($archive)
    $bytes[0] = $bytes[0] -bxor 1
    [IO.File]::WriteAllBytes($archive, $bytes)
    Assert-Rejected 'a changed archive'
}
finally {
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}
