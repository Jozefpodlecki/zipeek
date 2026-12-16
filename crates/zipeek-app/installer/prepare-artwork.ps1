[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '../../..')).Path
$scratch = Join-Path $repoRoot 'target/installer-artwork'
$artwork = Join-Path $PSScriptRoot 'artwork'
New-Item -ItemType Directory -Force $scratch, $artwork | Out-Null
$landscapePath = Join-Path $scratch 'ink.png'
& ffmpeg -v error -y -i (Join-Path $repoRoot 'crates/zipeek-web/static/backgrounds/ink.webp') $landscapePath
if ($LASTEXITCODE -ne 0) { throw 'FFmpeg could not decode the maintained Ink Minimal landscape.' }

$landscape = [System.Drawing.Image]::FromFile($landscapePath)
$logo = [System.Drawing.Image]::FromFile((Join-Path $PSScriptRoot '../icons/128x128@2x.png'))
$navy = [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml('#172c43'))
$gold = [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml('#e8c58a'))
$font = [System.Drawing.Font]::new('Segoe UI', 20, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
try {
    foreach ($kind in @('dialog', 'banner')) {
        $height = if ($kind -eq 'dialog') { 312 } else { 58 }
        $bitmap = [System.Drawing.Bitmap]::new(493, $height, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.Clear([System.Drawing.Color]::White)
            $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
            if ($kind -eq 'dialog') {
                $graphics.FillRectangle($navy, 0, 0, 164, 118)
                $graphics.DrawImage($logo, 20, 18, 48, 48)
                $graphics.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
                $graphics.DrawString('Zipeek', $font, [System.Drawing.Brushes]::White, 20, 76)
                $crop = [System.Drawing.Rectangle]::new(850, 0, 686, 812)
                $destination = [System.Drawing.Rectangle]::new(0, 118, 164, 194)
                $graphics.DrawImage($landscape, $destination, $crop, [System.Drawing.GraphicsUnit]::Pixel)
                $graphics.FillRectangle($gold, 0, 116, 164, 2)
            } else {
                $graphics.DrawImage($logo, 439, 9, 40, 40)
            }
            $bitmap.Save((Join-Path $artwork "msi-$kind.bmp"), [System.Drawing.Imaging.ImageFormat]::Bmp)
        } finally {
            $graphics.Dispose()
            $bitmap.Dispose()
        }
    }
} finally {
    $font.Dispose()
    $gold.Dispose()
    $navy.Dispose()
    $logo.Dispose()
    $landscape.Dispose()
}
