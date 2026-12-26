<#
.SYNOPSIS
    Installs the Poseidon Aquatic-Olympian Desktop App shortcut on Windows (Desktop & Start Menu).
.DESCRIPTION
    Copies target\poseidon.exe to %LOCALAPPDATA%\Poseidon\poseidon.exe, generates a native
    multi-size Trident .ico file, creates a silent windowless VBScript launcher so no black
    console window flashes, and pins "Poseidon" to your Desktop and Start Menu.
#>
[CmdletBinding()]
param(
    [string]$BinaryPath = (Join-Path (Split-Path -Parent $PSScriptRoot) "target\poseidon.exe"),
    [switch]$NoDesktopShortcut,
    [switch]$NoStartMenuShortcut,
    [switch]$LaunchNow
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $BinaryPath)) {
    throw "Poseidon binary not found at '$BinaryPath'. Run 'pwsh -File scripts/build.ps1 -SkipLint' first."
}

$installDir = Join-Path $env:LOCALAPPDATA "Poseidon"
New-Item -ItemType Directory -Path $installDir -Force | Out-Null

$installedExe = Join-Path $installDir "poseidon.exe"
Copy-Item -LiteralPath $BinaryPath -Destination $installedExe -Force

# Generate crisp Aquatic-Olympian Trident Windows .ico (64x64 PNG-embedded ICO)
$icoPath = Join-Path $installDir "poseidon.ico"
Add-Type -AssemblyName System.Drawing
$bmp = New-Object System.Drawing.Bitmap(64, 64)
$g = [System.Drawing.Graphics]::FromImage($bmp)
try {
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.Clear([System.Drawing.Color]::Transparent)

    $bgBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        (New-Object System.Drawing.Point(0, 0)),
        (New-Object System.Drawing.Point(64, 64)),
        [System.Drawing.Color]::FromArgb(255, 6, 19, 31),
        [System.Drawing.Color]::FromArgb(255, 14, 77, 100)
    )
    $goldPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(255, 212, 175, 55), 2.4)
    $goldBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 232, 196, 86))
    $cyanPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(255, 34, 211, 238), 3.0)
    $cyanBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(255, 34, 211, 238))

    # Rounded medallion
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $r = 14
    $path.AddArc(2, 2, $r * 2, $r * 2, 180, 90)
    $path.AddArc(62 - $r * 2, 2, $r * 2, $r * 2, 270, 90)
    $path.AddArc(62 - $r * 2, 62 - $r * 2, $r * 2, $r * 2, 0, 90)
    $path.AddArc(2, 62 - $r * 2, $r * 2, $r * 2, 90, 90)
    $path.CloseFigure()
    $g.FillPath($bgBrush, $path)
    $g.DrawPath($goldPen, $path)

    # Central Trident shaft & crown spear
    $g.FillRectangle($goldBrush, 30.2, 18, 3.6, 34)
    $spear = @(
        (New-Object System.Drawing.PointF(32, 9)),
        (New-Object System.Drawing.PointF(36.5, 19)),
        (New-Object System.Drawing.PointF(32, 16.5)),
        (New-Object System.Drawing.PointF(27.5, 19))
    )
    $g.FillPolygon($goldBrush, $spear)

    # Outer curved prongs
    $prongPen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(255, 232, 196, 86), 3.2)
    $prongPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $prongPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawBezier($prongPen, 18, 17, 17, 29, 22, 35, 32, 35.5)
    $g.DrawBezier($prongPen, 46, 17, 47, 29, 42, 35, 32, 35.5)
    $leftTip = @(
        (New-Object System.Drawing.PointF(18, 13)),
        (New-Object System.Drawing.PointF(21.5, 19.5)),
        (New-Object System.Drawing.PointF(14.5, 19.5))
    )
    $rightTip = @(
        (New-Object System.Drawing.PointF(46, 13)),
        (New-Object System.Drawing.PointF(49.5, 19.5)),
        (New-Object System.Drawing.PointF(42.5, 19.5))
    )
    $g.FillPolygon($goldBrush, $leftTip)
    $g.FillPolygon($goldBrush, $rightTip)

    # Crossbar & Aegean gem
    $g.FillRectangle($goldBrush, 26, 33.8, 12, 3.2)
    $gem = @(
        (New-Object System.Drawing.PointF(32, 32.8)),
        (New-Object System.Drawing.PointF(34.6, 35.4)),
        (New-Object System.Drawing.PointF(32, 38.0)),
        (New-Object System.Drawing.PointF(29.4, 35.4))
    )
    $g.FillPolygon($cyanBrush, $gem)

    # Aegean wave crest
    $cyanPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $cyanPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawBezier($cyanPen, 7, 49, 20, 44, 42, 54, 57, 47)

    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngBytes = $ms.ToArray()
    $ms.Dispose()

    # Write PNG-embedded Vista+ ICO file cleanly
    $fs = [System.IO.File]::Create($icoPath)
    $bw = New-Object System.IO.BinaryWriter($fs)
    try {
        $bw.Write([UInt16]0)   # Reserved
        $bw.Write([UInt16]1)   # Type = ICON
        $bw.Write([UInt16]1)   # Image count
        $bw.Write([Byte]64)    # Width
        $bw.Write([Byte]64)    # Height
        $bw.Write([Byte]0)     # Color count
        $bw.Write([Byte]0)     # Reserved
        $bw.Write([UInt16]1)   # Planes
        $bw.Write([UInt16]32)  # BitCount
        $bw.Write([UInt32]$pngBytes.Length)
        $bw.Write([UInt32]22)  # Offset (6 + 16)
        $bw.Write($pngBytes)
    } finally {
        $bw.Dispose()
        $fs.Dispose()
    }
} finally {
    $g.Dispose()
    $bmp.Dispose()
}

# Silent windowless launcher (no black console window when double-clicking Desktop icon!)
$vbsPath = Join-Path $installDir "PoseidonApp.vbs"
$vbsContent = @"
Set sh = CreateObject("WScript.Shell")
sh.Run """$installedExe"" app", 0, False
"@
Set-Content -LiteralPath $vbsPath -Value $vbsContent -Encoding ASCII

$wsh = New-Object -ComObject WScript.Shell
$created = @()

if (-not $NoDesktopShortcut) {
    $desk = [Environment]::GetFolderPath("Desktop")
    $lnkPath = Join-Path $desk "Poseidon.lnk"
    $sc = $wsh.CreateShortcut($lnkPath)
    $sc.TargetPath = "wscript.exe"
    $sc.Arguments = "`"$vbsPath`""
    $sc.WorkingDirectory = $installDir
    $sc.IconLocation = "$icoPath,0"
    $sc.Description = "Poseidon · Olympus Remote Worktree Sandbox App"
    $sc.Save()
    $created += $lnkPath
}

if (-not $NoStartMenuShortcut) {
    $programs = [Environment]::GetFolderPath("Programs")
    $startLnk = Join-Path $programs "Poseidon.lnk"
    $sc2 = $wsh.CreateShortcut($startLnk)
    $sc2.TargetPath = "wscript.exe"
    $sc2.Arguments = "`"$vbsPath`""
    $sc2.WorkingDirectory = $installDir
    $sc2.IconLocation = "$icoPath,0"
    $sc2.Description = "Poseidon · Olympus Remote Worktree Sandbox App"
    $sc2.Save()
    $created += $startLnk
}

Write-Host "[Poseidon] Installed app to $installDir" -ForegroundColor Cyan
Write-Host "[Poseidon] Icon generated: $icoPath" -ForegroundColor Yellow
foreach ($l in $created) {
    Write-Host "[Poseidon] Shortcut created: $l" -ForegroundColor Green
}

if ($LaunchNow) {
    Start-Process -FilePath "wscript.exe" -ArgumentList "`"$vbsPath`""
}
