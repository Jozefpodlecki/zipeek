[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Path,
    [ValidateSet('Standard', 'WithServices')]
    [string]$Profile = 'Standard'
)

$ErrorActionPreference = 'Stop'
$installer = New-Object -ComObject WindowsInstaller.Installer
$database = $installer.OpenDatabase((Resolve-Path -LiteralPath $Path).Path, 0)
function Read-Rows([string]$Query, [int]$Columns) {
    $view = $database.OpenView($Query)
    try {
        [void]$view.Execute()
        while ($record = $view.Fetch()) {
            $values = @(for ($column = 1; $column -le $Columns; $column++) { $record.StringData($column) })
            [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($record)
            ,$values
        }
    } finally {
        [void]$view.Close()
        [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($view)
    }
}

try {
    $properties = @{}
    Read-Rows 'SELECT `Property`, `Value` FROM `Property`' 2 | ForEach-Object { $properties[$_[0]] = $_[1] }
    $expected = @{
        ProductName = 'Zipeek'
        Manufacturer = 'jozef'
        UpgradeCode = '{C6D95E5B-571B-5055-A1A4-690EE59887CB}'
        ARPPRODUCTICON = 'ProductIcon'
    }
    foreach ($key in $expected.Keys) {
        if ($properties[$key] -ne $expected[$key]) { throw "Unexpected MSI ${key}: $($properties[$key])" }
    }
    $config = Get-Content -Raw (Join-Path $PSScriptRoot '../tauri.conf.json') | ConvertFrom-Json
    if ($properties.ProductVersion -ne $config.version) { throw 'MSI version differs from application configuration.' }
    $components = @{}
    Read-Rows 'SELECT `Component`, `Directory_` FROM `Component`' 2 | ForEach-Object { $components[$_[0]] = $_[1] }
    $fileDirectories = @{}
    foreach ($row in @(Read-Rows 'SELECT `FileName`, `Component_` FROM `File`' 2)) {
        $name = $row[0] -replace '^.*\|', ''
        if (-not $fileDirectories.ContainsKey($name)) { $fileDirectories[$name] = @() }
        $fileDirectories[$name] += $components[$row[1]]
    }
    foreach ($name in @('zipeek-app.exe', 'duckdb.dll', 'hanzi.duckdb', 'fts.duckdb_extension')) {
        if (-not $fileDirectories.ContainsKey($name)) { throw "Missing MSI resource: $name" }
        $directories = @($fileDirectories[$name])
        if ($directories.Count -ne 1 -or -not $directories[0]) {
            throw "Expected exactly one MSI resource in a valid component directory: $name"
        }
    }
    $hostDirectories = @($fileDirectories['zipeek-app.exe'])
    if ($hostDirectories.Count -ne 1 -or -not $hostDirectories[0]) { throw 'Expected one host executable directory.' }
    foreach ($name in @('zipeek-ai-server.exe', 'zipeek-image-server.exe', 'zipeek-tts-stt.exe')) {
        if ($Profile -eq 'Standard') {
            if ($fileDirectories.ContainsKey($name)) { throw "Unexpected service in standard MSI: $name" }
        } else {
            if (-not $fileDirectories.ContainsKey($name)) { throw "Missing bundled service: $name" }
            $directories = @($fileDirectories[$name])
            if ($directories.Count -ne 1 -or $directories[0] -ne $hostDirectories[0]) {
                throw "Bundled service must be installed beside Zipeek: $name"
            }
        }
    }
    $shortcuts = @(Read-Rows 'SELECT `Name` FROM `Shortcut`' 1 | ForEach-Object { $_[0] -replace '^.*\|', '' })
    if ($shortcuts -notcontains 'Zipeek') { throw 'Missing branded application shortcut.' }
    $binaries = @(Read-Rows 'SELECT `Name` FROM `Binary`' 1 | ForEach-Object { $_[0] })
    foreach ($name in @('WixUI_Bmp_Banner', 'WixUI_Bmp_Dialog')) {
        if ($binaries -notcontains $name) { throw "Missing wizard bitmap: $name" }
    }
    # Verify that light applied the source-owned localization geometry to the package.
    [xml]$locale = Get-Content -Raw (Join-Path $PSScriptRoot 'en-US.wxl')
    $controls = @{}
    foreach ($row in @(Read-Rows 'SELECT `Dialog_`, `Control`, `X`, `Y`, `Width`, `Height`, `Text` FROM `Control`' 7)) {
        $controls["$($row[0])/$($row[1])"] = $row
    }
    foreach ($override in $locale.SelectNodes('//*[local-name()="UI"]')) {
        $key = "$($override.Dialog)/$($override.Control)"
        if (-not $controls.ContainsKey($key)) { throw "Missing localized MSI control: $key" }
        $row = $controls[$key]
        $dimensions = @('X', 'Y', 'Width', 'Height')
        for ($i = 0; $i -lt $dimensions.Count; $i++) {
            $attribute = $override.GetAttribute($dimensions[$i])
            if ($attribute -ne '' -and [int]$row[$i + 2] -ne [int]$attribute) {
                throw "MSI localization geometry differs for $key ($($dimensions[$i]))."
            }
        }
    }
    $titles = @{
        'WelcomeDlg/Title' = 'WelcomeDlgTitle'
        'MaintenanceWelcomeDlg/Title' = 'MaintenanceWelcomeDlgTitle'
        'MaintenanceTypeDlg/Title' = 'MaintenanceTypeDlgTitle'
        'InstallDirDlg/Title' = 'InstallDirDlgTitle'
        'VerifyReadyDlg/InstallTitle' = 'VerifyReadyDlgInstallTitle'
        'VerifyReadyDlg/RemoveTitle' = 'VerifyReadyDlgRemoveTitle'
        'ExitDialog/Title' = 'ExitDialogTitle'
    }
    foreach ($key in $titles.Keys) {
        $expectedTitle = $locale.SelectSingleNode("//*[local-name()='String' and @Id='$($titles[$key])']").InnerText
        if (-not $controls.ContainsKey($key) -or $controls[$key][6] -cne $expectedTitle) {
            throw "MSI localized title differs for $key."
        }
    }
    Write-Output "Verified Zipeek MSI $($properties.ProductVersion) ($Profile): upgrade identity, publisher, icon, shortcuts, wizard bitmaps, localized layout and titles, and native resources."
} finally {
    [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($database)
    [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($installer)
}
