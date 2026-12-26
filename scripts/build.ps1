#Requires -Version 5.1
<#
.SYNOPSIS
    Build, check, lint, and test Poseidon using the native Windows Blood toolchain.
#>
[CmdletBinding()]
param(
    [switch]$Dev,
    [switch]$SkipLint,
    [switch]$SkipTests,
    [switch]$CheckOnly,
    [string]$OutPath = "target\poseidon.exe"
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    # Locate Blood binary
    $bloodBin = Join-Path $env:LOCALAPPDATA "Programs\Blood\bin"
    if (Test-Path (Join-Path $bloodBin "blood.exe")) {
        $env:PATH = "$bloodBin;$env:PATH"
    }
    if (-not (Get-Command blood -ErrorAction SilentlyContinue)) {
        throw "Blood compiler not found on PATH or in $bloodBin. Install Blood v0.0.23+ first."
    }

    # Auto-wire MSVC + Windows SDK environment if LIB is missing
    if (-not $env:LIB -or -not ($env:LIB -match "ucrt")) {
        $vsRoots = @(
            "C:\Program Files\Microsoft Visual Studio\2022",
            "C:\Program Files (x86)\Microsoft Visual Studio\2022"
        )
        $vsEdition = $null
        foreach ($r in $vsRoots) {
            if (Test-Path $r) {
                $found = Get-ChildItem $r -Directory -ErrorAction SilentlyContinue |
                    Where-Object { Test-Path (Join-Path $_.FullName "VC\Tools\MSVC") } |
                    Select-Object -First 1
                if ($found) { $vsEdition = $found.FullName; break }
            }
        }
        if ($vsEdition) {
            $msvcDir = Get-ChildItem (Join-Path $vsEdition "VC\Tools\MSVC") -Directory |
                Sort-Object Name -Descending | Select-Object -First 1 -ExpandProperty FullName
            $sdkLibRoot = "C:\Program Files (x86)\Windows Kits\10\Lib"
            $sdkBinRoot = "C:\Program Files (x86)\Windows Kits\10\bin"
            $sdkVer = Get-ChildItem $sdkLibRoot -Directory |
                Sort-Object Name -Descending | Select-Object -First 1 -ExpandProperty Name
            $env:LIB = "$msvcDir\lib\x64;$sdkLibRoot\$sdkVer\ucrt\x64;$sdkLibRoot\$sdkVer\um\x64"
            $env:PATH = "$msvcDir\bin\Hostx64\x64;$sdkBinRoot\$sdkVer\x64;$env:PATH"
        }
    }

    # One version, three manifests: refuse to build when they drift apart
    $versions = [ordered]@{
        "src\cli.blood"      = 'VERSION: str = "([^"]+)"'
        "package.blood"      = 'version: "([^"]+)"'
        "desktop\Cargo.toml" = '(?m)^version = "([^"]+)"'
    }
    $found = foreach ($file in $versions.Keys) {
        $m = [regex]::Match((Get-Content -Raw -LiteralPath $file), $versions[$file])
        if (-not $m.Success) { throw "No version found in $file" }
        [pscustomobject]@{ File = $file; Version = $m.Groups[1].Value }
    }
    if (@($found.Version | Select-Object -Unique).Count -ne 1) {
        throw "Version mismatch: $(($found | ForEach-Object { "$($_.File) $($_.Version)" }) -join ', ')"
    }

    Write-Host "[Poseidon] Checking sources..." -ForegroundColor Cyan
    blood check
    if ($LASTEXITCODE -ne 0) { throw "blood check failed with exit code $LASTEXITCODE" }

    if (-not $SkipLint) {
        Write-Host "[Poseidon] Running blood lint..." -ForegroundColor Cyan
        blood lint
        if ($LASTEXITCODE -ne 0) { throw "blood lint failed with exit code $LASTEXITCODE" }
    }

    if (-not $SkipTests) {
        Write-Host "[Poseidon] Running blood test..." -ForegroundColor Cyan
        blood test
        if ($LASTEXITCODE -ne 0) { throw "blood test failed with exit code $LASTEXITCODE" }
    }

    if (-not $CheckOnly) {
        $outDir = Split-Path -Parent $OutPath
        if ($outDir -and -not (Test-Path $outDir)) {
            New-Item -ItemType Directory -Force -Path $outDir | Out-Null
        }
        $absOut = [System.IO.Path]::GetFullPath((Join-Path $repoRoot $OutPath))
        Write-Host "[Poseidon] Building native binary -> $absOut" -ForegroundColor Yellow
        if ($Dev) {
            blood build --dev poseidon.main -o $absOut
        } else {
            blood build poseidon.main -o $absOut
        }
        if ($LASTEXITCODE -ne 0) { throw "blood build failed with exit code $LASTEXITCODE" }
        Write-Host "[Poseidon] Build complete: $absOut" -ForegroundColor Green
    }
} finally {
    Pop-Location
}
