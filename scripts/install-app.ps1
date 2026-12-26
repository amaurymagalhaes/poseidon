<#
.SYNOPSIS
    Installs the native Windows Poseidon Desktop App (PoseidonDesktop.exe + Blood backend)
    and creates Desktop & Start Menu shortcuts with the Aquatic-Olympian Trident icon.
.DESCRIPTION
    Copies target\poseidon.exe and desktop\target\release\PoseidonDesktop.exe into
    %LOCALAPPDATA%\Poseidon\, embeds/copies the Trident icon, and creates native Windows
    shortcuts pointing directly to PoseidonDesktop.exe (true Win32 + WebView2 desktop window,
    zero browser tabs, zero Electron, zero console window).
#>
[CmdletBinding()]
param(
    [string]$BinaryPath = (Join-Path (Split-Path -Parent $PSScriptRoot) "target\poseidon.exe"),
    [string]$DesktopExePath = (Join-Path (Split-Path -Parent $PSScriptRoot) "desktop\target\release\PoseidonDesktop.exe"),
    [switch]$NoDesktopShortcut,
    [switch]$NoStartMenuShortcut,
    [switch]$LaunchNow
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot

if (-not (Test-Path -LiteralPath $BinaryPath)) {
    throw "Poseidon Blood binary not found at '$BinaryPath'. Run 'pwsh -File scripts/build.ps1 -SkipLint' first."
}

$installDir = Join-Path $env:LOCALAPPDATA "Poseidon"
New-Item -ItemType Directory -Path $installDir -Force | Out-Null

$installedExe = Join-Path $installDir "poseidon.exe"
Copy-Item -LiteralPath $BinaryPath -Destination $installedExe -Force

# Copy or build native PoseidonDesktop.exe (respecting CARGO_TARGET_DIR)
$candidatePaths = @($DesktopExePath, (Join-Path $repoRoot "target\PoseidonDesktop.exe"))
if ($env:CARGO_TARGET_DIR) {
    $candidatePaths += (Join-Path $env:CARGO_TARGET_DIR "release\PoseidonDesktop.exe")
}
$resolvedDesktopExe = $candidatePaths | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
$hasDesktopExe = [bool]$resolvedDesktopExe
if (-not $hasDesktopExe) {
    $desktopDir = Join-Path $repoRoot "desktop"
    if ((Test-Path -LiteralPath (Join-Path $desktopDir "Cargo.toml")) -and (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Write-Host "[Poseidon] Building native desktop shell (desktop/ -> PoseidonDesktop.exe)..." -ForegroundColor Cyan
        Push-Location $desktopDir
        try {
            & cargo build --release
            if ($LASTEXITCODE -eq 0) {
                $resolvedDesktopExe = $candidatePaths | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
                $hasDesktopExe = [bool]$resolvedDesktopExe
            }
        } finally {
            Pop-Location
        }
    }
}

$icoPath = Join-Path $installDir "poseidon-fresco.ico"
$repoIco = Join-Path $repoRoot "assets\poseidon.ico"
if (Test-Path -LiteralPath $repoIco) {
    Copy-Item -LiteralPath $repoIco -Destination $icoPath -Force
    Copy-Item -LiteralPath $repoIco -Destination (Join-Path $installDir "poseidon.ico") -Force
}

$targetExe = $installedExe
$targetArgs = "app"
if ($hasDesktopExe) {
    $installedDesktop = Join-Path $installDir "PoseidonDesktop.exe"
    Copy-Item -LiteralPath $resolvedDesktopExe -Destination $installedDesktop -Force
    $targetExe = $installedDesktop
    $targetArgs = ""
    # Remove legacy VBS wrapper if present
    Remove-Item -LiteralPath (Join-Path $installDir "PoseidonApp.vbs") -Force -ErrorAction SilentlyContinue
}

$wsh = New-Object -ComObject WScript.Shell
$created = @()

if (-not $NoDesktopShortcut) {
    $desk = [Environment]::GetFolderPath("Desktop")
    $lnkPath = Join-Path $desk "Poseidon.lnk"
    $sc = $wsh.CreateShortcut($lnkPath)
    $sc.TargetPath = $targetExe
    $sc.Arguments = $targetArgs
    $sc.WorkingDirectory = $installDir
    if (Test-Path -LiteralPath $icoPath) {
        $sc.IconLocation = "$icoPath,0"
    }
    $sc.Description = "Poseidon · Olympus Remote Worktree Sandbox Desktop App"
    $sc.Save()
    $created += $lnkPath
}

if (-not $NoStartMenuShortcut) {
    $programs = [Environment]::GetFolderPath("Programs")
    $startLnk = Join-Path $programs "Poseidon.lnk"
    $sc2 = $wsh.CreateShortcut($startLnk)
    $sc2.TargetPath = $targetExe
    $sc2.Arguments = $targetArgs
    $sc2.WorkingDirectory = $installDir
    if (Test-Path -LiteralPath $icoPath) {
        $sc2.IconLocation = "$icoPath,0"
    }
    $sc2.Description = "Poseidon · Olympus Remote Worktree Sandbox Desktop App"
    $sc2.Save()
    $created += $startLnk
}

Write-Host "[Poseidon] Installed to $installDir" -ForegroundColor Cyan
Write-Host "[Poseidon] App target: $targetExe" -ForegroundColor Yellow
foreach ($l in $created) {
    Write-Host "[Poseidon] Shortcut created: $l" -ForegroundColor Green
}

# Notify Windows Explorer immediately so Desktop & Taskbar flush cached icons
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class ShellIconFlush {
  [DllImport("shell32.dll")]
  public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@ -ErrorAction SilentlyContinue
[ShellIconFlush]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)

if ($LaunchNow) {
    if ($targetArgs) {
        Start-Process -FilePath $targetExe -ArgumentList $targetArgs -WorkingDirectory $installDir
    } else {
        Start-Process -FilePath $targetExe -WorkingDirectory $installDir
    }
}
