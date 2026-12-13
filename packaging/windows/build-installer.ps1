[CmdletBinding()]
param(
    [string]$AppVersion,
    [string]$Tag,
    [string]$SourceExe,
    [string]$OutputDir
)

$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path

if (-not $AppVersion) {
    $versionLine = Select-String -LiteralPath (Join-Path $repoRoot 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
    if (-not $versionLine) { throw 'Workspace version not found in Cargo.toml.' }
    $AppVersion = $versionLine.Matches[0].Groups[1].Value
}
if (-not $Tag) { $Tag = "v$AppVersion" }
if (-not $SourceExe) { $SourceExe = Join-Path $repoRoot 'target/release/vnkey.exe' }
if (-not $OutputDir) { $OutputDir = Join-Path $repoRoot 'target/installer' }

$source = (Resolve-Path -LiteralPath $SourceExe).Path
$output = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDir)
$baseName = "VnKeyHT-$Tag-windows-x64-setup"
$script = Join-Path $PSScriptRoot 'vnkey.iss'

$candidates = @(
    $env:ISCC
    (Join-Path $repoRoot '.tools/innosetup/ISCC.exe')
    "$([Environment]::GetEnvironmentVariable('ProgramFiles(x86)'))\Inno Setup 6\ISCC.exe"
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)
$iscc = $candidates | Where-Object { $_ -and (Test-Path -LiteralPath $_ -PathType Leaf) } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 ISCC.exe not found. Set ISCC to the compiler path.' }
$iscc = (Resolve-Path -LiteralPath $iscc).Path

New-Item -ItemType Directory -Path $output -Force | Out-Null
& $iscc "/DAppVersion=$AppVersion" "/DSourceExe=$source" "/DOutputBaseFilename=$baseName" "/O$output" $script
if ($LASTEXITCODE -ne 0) { throw "ISCC exited with code $LASTEXITCODE." }

$installer = Get-Item -LiteralPath (Join-Path $output "$baseName.exe")
Write-Host "Installer: $($installer.FullName)"
