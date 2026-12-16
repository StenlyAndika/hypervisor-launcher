<#
.SYNOPSIS
Builds the portable Hypervisor Launcher (single self-contained exe + kvc.exe).

.DESCRIPTION
Produces dist\Hypervisor-Launcher.exe and copies the shipped kvc.exe next to it, so the
folder holds exactly the two files the app needs at runtime.

The frontend (SvelteKit + Vite + Tailwind) is compiled into the Rust binary, so the result is
one exe: no build\ folder, no Node, no DLLs. Requires the MSVC toolchain (link.exe) and the
Windows SDK, which this script locates itself via vswhere.

.PARAMETER SkipFrontend
Reuse the existing build\ folder instead of re-running vite build.

.PARAMETER Clean
Remove src-tauri\target\release and dist before building (full rebuild).

.EXAMPLE
.\build.ps1
.EXAMPLE
.\build.ps1 -Clean
#>
[CmdletBinding()]
param(
    [switch]$SkipFrontend,
    [switch]$Clean,
    [switch]$Help
)

$ErrorActionPreference = 'Stop'
if ($Help) { Get-Help $PSCommandPath -Detailed; return }

# Resolve a package manager executable even when it is not on the user's PATH
# (this machine has pnpm installed only inside the Hermes toolchain directory).
function Resolve-Tool([string]$Name, [string]$FallbackGlob) {
    $cmd = Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($cmd) { return $cmd.Source }
    foreach ($pattern in @($FallbackGlob)) {
        if (-not $pattern) { continue }
        $hit = Get-ChildItem -Path $pattern -File -ErrorAction SilentlyContinue |
            Sort-Object FullName -Descending | Select-Object -First 1
        if ($hit) { return $hit.FullName }
    }
    throw "$Name not found. Install it, or add it to PATH. Tried: $FallbackGlob"
}

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root
try {
    # ---------------------------------------------------------------- toolchain
    $cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
    if (-not (Test-Path $cargo)) {
        throw "cargo not found at $cargo. Install Rust: https://rustup.rs"
    }

    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) { throw "vswhere not found. Install Visual Studio Build Tools." }

    $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if (-not $vsPath) { throw "No MSVC toolset found. Install 'Desktop development with C++'." }

    $msvcRoot = Get-ChildItem (Join-Path $vsPath 'VC\Tools\MSVC') -Directory |
        Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
    if (-not $msvcRoot) { throw "No MSVC toolset directory under $vsPath\VC\Tools\MSVC" }

    $sdkLib = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10'
    $sdkVer = Get-ChildItem (Join-Path $sdkLib 'Lib') -Directory |
        Where-Object Name -Match '^10\.' | Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
    if (-not $sdkVer) { throw "No Windows 10/11 SDK found under $sdkLib" }

    $env:Path = (@(
        (Join-Path $env:USERPROFILE '.cargo\bin'),
        (Join-Path $msvcRoot.FullName 'bin\Hostx64\x64'),
        (Join-Path $sdkLib "bin\$($sdkVer.Name)\x64")
    ) -join ';') + ';' + $env:Path

    $env:LIB = (@(
        (Join-Path $msvcRoot.FullName 'lib\x64'),
        (Join-Path $sdkLib "Lib\$($sdkVer.Name)\ucrt\x64"),
        (Join-Path $sdkLib "Lib\$($sdkVer.Name)\um\x64")
    ) -join ';')

    $env:INCLUDE = (@(
        (Join-Path $msvcRoot.FullName 'include'),
        (Join-Path $sdkLib "Include\$($sdkVer.Name)\ucrt"),
        (Join-Path $sdkLib "Include\$($sdkVer.Name)\um"),
        (Join-Path $sdkLib "Include\$($sdkVer.Name)\shared")
    ) -join ';')

    $pnpm = Resolve-Tool 'pnpm' "$env:LOCALAPPDATA\hermes\tools\pnpm-*\pnpm.exe, $env:APPDATA\npm\pnpm.cmd, $env:ProgramFiles\nodejs\pnpm.cmd"

    Write-Host "MSVC   $($msvcRoot.Name)"
    Write-Host "SDK    $($sdkVer.Name)"

    # ------------------------------------------------------------------ clean
    if ($Clean) {
        Write-Host "Cleaning target\release and dist..." -ForegroundColor Yellow
        Remove-Item -Recurse -Force (Join-Path $root 'src-tauri\target') -ErrorAction SilentlyContinue
        Remove-Item -Recurse -Force (Join-Path $root 'dist') -ErrorAction SilentlyContinue
    }

    # --------------------------------------------------------------- frontend
    if (-not $SkipFrontend) {
        Write-Host "Building frontend..." -ForegroundColor Cyan
        & $pnpm run build
        if ($LASTEXITCODE -ne 0) { throw "vite build failed" }
    } elseif (-not (Test-Path (Join-Path $root 'build\index.html'))) {
        throw "build\index.html missing - cannot skip the frontend build."
    }

    # ------------------------------------------------------------------- rust
    Write-Host "Building release binary..." -ForegroundColor Cyan
    # TAURI_ENV_* keeps tauri-build on the bundled frontend instead of a dev URL.
    $env:TAURI_ENV_PLATFORM = 'windows'
    $env:TAURI_ENV_ARCH = 'x86_64'
    $env:TAURI_ENV_FAMILY = 'windows'
    $env:TAURI_ENV_DEBUG = 'false'

    Push-Location (Join-Path $root 'src-tauri')
    try {
        & $cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
    } finally { Pop-Location }

    # -------------------------------------------------------------- packaging
    $exe = Join-Path $root 'src-tauri\target\release\Hypervisor-Launcher.exe'
    if (-not (Test-Path $exe)) {
        # fall back to the crate-name spelling if the [[bin]] entry was edited
        $exe = Join-Path $root 'src-tauri\target\release\hypervisor-launcher.exe'
    }
    if (-not (Test-Path $exe)) { throw "Build produced no executable in target\release." }

    # Bundled tool lives in assets/ so the project root stays readable.
    $kvc = Join-Path $root 'assets\kvc.exe'
    if (-not (Test-Path $kvc)) { throw "kvc.exe missing from assets\ - see README." }

    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    Copy-Item $exe (Join-Path $dist 'Hypervisor-Launcher.exe') -Force
    Copy-Item $kvc (Join-Path $dist 'kvc.exe') -Force

    # ------------------------------------------------------------- verification
    $shipped = Join-Path $dist 'Hypervisor-Launcher.exe'
    $bytes = [System.IO.File]::ReadAllBytes($shipped)
    $text = [System.Text.Encoding]::UTF8.GetString($bytes)
    $checks = [ordered]@{
        'requireAdministrator manifest' = $text.Contains('requireAdministrator')
        'comctl32 v6 dependency'        = $text.Contains('Common-Controls')
        'frontend embedded (_app)'      = $text.Contains('_app/immutable')
    }
    Write-Host ''
    Write-Host 'Verification:' -ForegroundColor Cyan
    $failed = $false
    foreach ($k in $checks.Keys) {
        $ok = $checks[$k]
        if (-not $ok) { $failed = $true }
        $mark = if ($ok) { 'OK  ' } else { 'FAIL' }
        $colour = if ($ok) { 'Green' } else { 'Red' }
        Write-Host ("  [{0}] {1}" -f $mark, $k) -ForegroundColor $colour
    }

    $size = [math]::Round((Get-Item $shipped).Length / 1MB, 2)
    Write-Host ''
    Write-Host "dist\Hypervisor-Launcher.exe  $size MB"
    Write-Host "dist\kvc.exe                 $([math]::Round((Get-Item (Join-Path $dist 'kvc.exe')).Length / 1MB, 2)) MB"
    Write-Host ''
    Write-Host 'Done. Ship the dist folder as-is (two files).' -ForegroundColor Green

    if ($failed) { exit 1 }
} finally {
    Pop-Location
}
