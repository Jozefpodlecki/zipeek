[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Path,
    [string]$PreviousPath
)

$ErrorActionPreference = 'Stop'
$installer = New-Object -ComObject WindowsInstaller.Installer

function Read-Table($Database, [string]$Name, [string[]]$Columns) {
    $selection = ($Columns | ForEach-Object { '`' + $_ + '`' }) -join ', '
    $view = $Database.OpenView(('SELECT {0} FROM `{1}`' -f $selection, $Name))
    try {
        [void]$view.Execute()
        while ($record = $view.Fetch()) {
            try {
                $row = [ordered]@{}
                for ($index = 0; $index -lt $Columns.Count; $index++) {
                    $row[$Columns[$index]] = $record.StringData($index + 1)
                }
                [pscustomobject]$row
            } finally {
                [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($record)
            }
        }
    } finally {
        [void]$view.Close()
        [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($view)
    }
}

function Read-Package([string]$PackagePath) {
    $resolved = (Resolve-Path -LiteralPath $PackagePath).Path
    $before = (Get-FileHash -LiteralPath $resolved -Algorithm SHA256).Hash
    $database = $installer.OpenDatabase($resolved, 0)
    try {
        $summary = $installer.GetType().InvokeMember('SummaryInformation', 'GetProperty', $null, $installer, @($resolved, 0))
        try {
            $packageCode = $summary.GetType().InvokeMember('Property', 'GetProperty', $null, $summary, @(9))
        } finally {
            [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($summary)
        }
        $available = @(Read-Table $database '_Tables' @('Name') | ForEach-Object { $_.Name })
        $specifications = [ordered]@{
            Property = @('Property', 'Value')
            Upgrade = @('UpgradeCode', 'VersionMin', 'VersionMax', 'Language', 'Attributes', 'Remove', 'ActionProperty')
            InstallExecuteSequence = @('Action', 'Condition', 'Sequence')
            InstallUISequence = @('Action', 'Condition', 'Sequence')
            Component = @('Component', 'ComponentId', 'Directory_', 'Attributes', 'Condition', 'KeyPath')
            Directory = @('Directory', 'Directory_Parent', 'DefaultDir')
            File = @('File', 'Component_', 'FileName', 'FileSize', 'Version', 'Language', 'Attributes', 'Sequence')
            RemoveFile = @('FileKey', 'Component_', 'FileName', 'DirProperty', 'InstallMode')
            Dialog = @('Dialog', 'Title')
            Control = @('Dialog_', 'Control', 'Type', 'Attributes', 'Property', 'Text')
            ControlCondition = @('Dialog_', 'Control_', 'Action', 'Condition')
            ControlEvent = @('Dialog_', 'Control_', 'Event', 'Argument', 'Condition', 'Ordering')
        }
        $tables = [ordered]@{}
        foreach ($name in $specifications.Keys) {
            if ($available -contains $name) {
                $tables[$name] = @(Read-Table $database $name $specifications[$name])
            }
        }
        foreach ($required in @('Property', 'File')) {
            if (-not $tables.Contains($required) -or $tables[$required].Count -eq 0) {
                throw "Missing or empty required MSI table: $required"
            }
        }
        $properties = @{}
        foreach ($row in $tables.Property) { $properties[$row.Property] = $row.Value }
        foreach ($key in @('ProductName', 'ProductVersion', 'ProductCode', 'UpgradeCode')) {
            if (-not $properties[$key]) { throw "Missing MSI property: $key" }
        }
        if (-not $packageCode) { throw 'Missing MSI PackageCode.' }
        $identity = [ordered]@{
            product_name = $properties.ProductName
            product_version = $properties.ProductVersion
            product_code = $properties.ProductCode
            upgrade_code = $properties.UpgradeCode
            package_code = $packageCode
        }
    } finally {
        [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($database)
    }
    $after = (Get-FileHash -LiteralPath $resolved -Algorithm SHA256).Hash
    if ($before -ne $after) { throw 'MSI changed during inspection. Stop concurrent packaging and retry.' }
    [pscustomobject]@{
        path = $resolved
        sha256 = $after
        identity = [pscustomobject]$identity
        absent_tables = @($specifications.Keys | Where-Object { -not $tables.Contains($_) })
        tables = $tables
    }
}

function Compare-Packages($Previous, $Current) {
    $old = $Previous.identity
    $new = $Current.identity
    [ordered]@{
        same_version = $old.product_version -eq $new.product_version
        same_product_code = $old.product_code -eq $new.product_code
        same_upgrade_code = $old.upgrade_code -eq $new.upgrade_code
        same_package_code = $old.package_code -eq $new.package_code
        same_archive_hash = $Previous.sha256 -eq $Current.sha256
        file_table_changes = @(Compare-Object -ReferenceObject @($Previous.tables.File) -DifferenceObject @($Current.tables.File) -Property File, Component_, FileName, FileSize, Version, Language, Attributes, Sequence -PassThru)
    }
}

try {
    $current = Read-Package $Path
    $report = [ordered]@{
        format_version = 1
        current = $current
    }
    if ($PreviousPath) {
        $previous = Read-Package $PreviousPath
        $report.previous = $previous
        $report.comparison = Compare-Packages $previous $current
    }
    $report | ConvertTo-Json -Depth 10
} finally {
    [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($installer)
}
