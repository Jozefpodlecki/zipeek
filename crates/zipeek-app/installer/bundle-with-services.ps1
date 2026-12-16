[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet('x86_64-pc-windows-msvc')]
    [string]$Target,
    [switch]$NoSign
)

$ErrorActionPreference = 'Stop'
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '../../..')).Path
$appRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$releaseRoot = Join-Path $repoRoot "target/$Target/release"
$config = Get-Content -Raw (Join-Path $appRoot 'tauri.conf.json') | ConvertFrom-Json
$overlayPath = Join-Path $appRoot 'tauri.windows-with-services.conf.json'
$overlay = Get-Content -Raw $overlayPath | ConvertFrom-Json

function Require-File([string]$Path) {
    $item = Get-Item -LiteralPath $Path -ErrorAction Stop
    if ($item.PSIsContainer -or $item.Length -le 0) { throw "Missing or empty packaging input: $Path" }
    $item
}

$rustcInfo = & rustc -vV
if ($LASTEXITCODE -ne 0 -or $rustcInfo -notcontains "host: $Target") {
    throw "The release sidecar staging command requires Rust host $Target."
}
$hostBinary = Require-File (Join-Path $releaseRoot "$($config.mainBinaryName).exe")
if ($hostBinary.VersionInfo.ProductName -ne $config.productName) {
    throw 'Host product metadata differs from configuration. Run cargo make desktop-release-build first.'
}
$hostVersion = $hostBinary.VersionInfo
$expectedVersion = [version]$config.version
if ($hostVersion.ProductMajorPart -ne $expectedVersion.Major -or
    $hostVersion.ProductMinorPart -ne $expectedVersion.Minor -or
    $hostVersion.ProductBuildPart -ne $expectedVersion.Build) {
    throw 'Host version differs from configuration. Run cargo make desktop-release-build first.'
}
$inputHashes = [ordered]@{}
$inputHashes[$hostBinary.Name] = (Get-FileHash -LiteralPath $hostBinary.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
foreach ($binary in $overlay.bundle.externalBin) {
    $name = Split-Path $binary -Leaf
    $source = Require-File (Join-Path $releaseRoot "$name.exe")
    $staged = Require-File (Join-Path $appRoot "$binary-$Target.exe")
    $sourceHash = (Get-FileHash -LiteralPath $source.FullName -Algorithm SHA256).Hash
    if ((Get-FileHash -LiteralPath $staged.FullName -Algorithm SHA256).Hash -ne $sourceHash) {
        throw "Staged service differs from its release executable: $name. Run cargo make desktop-services-stage."
    }
    $inputHashes[$source.Name] = $sourceHash.ToLowerInvariant()
}

$runName = '{0}-{1}' -f (Get-Date -Format 'yyyyMMdd-HHmmss'), [guid]::NewGuid().ToString('N')
$packageRoot = Join-Path $repoRoot "target/installer-with-services/$runName"
$packageRelease = Join-Path $packageRoot "$Target/release"
New-Item -ItemType Directory -Path $packageRelease -Force | Out-Null
$packagingHost = Join-Path $packageRelease $hostBinary.Name
Copy-Item -LiteralPath $hostBinary.FullName -Destination $packagingHost
if ((Get-FileHash -LiteralPath $packagingHost -Algorithm SHA256).Hash.ToLowerInvariant() -ne $inputHashes[$hostBinary.Name]) {
    throw 'Host executable changed during staging. Stop concurrent builds and retry.'
}
$previousTargetDir = $env:CARGO_TARGET_DIR
$previousTemp = $env:TEMP
$previousTmp = $env:TMP
$packageTemp = Join-Path $packageRoot 'temp'
New-Item -ItemType Directory -Path $packageTemp | Out-Null
$bundleArgs = @('tauri', 'bundle', '--target', $Target, '--bundles', 'msi,nsis', '--config', $overlayPath)
if ($NoSign) { $bundleArgs += '--no-sign' }
Push-Location $appRoot
try {
    $env:CARGO_TARGET_DIR = $packageRoot
    $env:TEMP = $packageTemp
    $env:TMP = $packageTemp
    & cargo @bundleArgs
    if ($LASTEXITCODE -ne 0) { throw "Tauri bundling failed. Retained packaging workspace: $packageRoot" }
} finally {
    $env:CARGO_TARGET_DIR = $previousTargetDir
    $env:TEMP = $previousTemp
    $env:TMP = $previousTmp
    Pop-Location
}

$bundleRoot = Join-Path $packageRelease 'bundle'
$msi = @(Get-ChildItem -LiteralPath (Join-Path $bundleRoot 'msi') -File -Filter '*.msi')
$nsis = @(Get-ChildItem -LiteralPath (Join-Path $bundleRoot 'nsis') -File -Filter '*.exe')
if ($msi.Count -eq 0 -or $nsis.Count -eq 0) { throw "Expected both installer formats: $bundleRoot" }
foreach ($installer in $msi) {
    & cargo run --locked --manifest-path (Join-Path $repoRoot "Cargo.toml") -p zipeek-cli -- verify-msi --path $installer.FullName --profile with-services
    if ($LASTEXITCODE -ne 0) { throw "MSI verification failed: $($installer.FullName)" }
}
$artifacts = @(foreach ($installer in @($msi) + @($nsis)) {
    if ($installer.Length -le 0) { throw "Empty installer: $($installer.FullName)" }
    [ordered]@{
        path = "$($installer.Directory.Name)/$($installer.Name)"
        size_bytes = $installer.Length
        sha256 = (Get-FileHash -LiteralPath $installer.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    }
})
$manifest = Join-Path $bundleRoot 'with-services-manifest.json'
[ordered]@{
    format_version = 1
    profile = 'with-services'
    version = $config.version
    target = $Target
    input_sha256 = $inputHashes
    artifacts = $artifacts
} | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath "$manifest.part" -Encoding UTF8
Move-Item -LiteralPath "$manifest.part" -Destination $manifest
Write-Output "With-services installers: $bundleRoot"
$artifacts | ForEach-Object { Write-Output "$($_.path) ($($_.size_bytes) bytes) SHA-256: $($_.sha256)" }
