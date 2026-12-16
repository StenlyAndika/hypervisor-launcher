<#
.SYNOPSIS
Starts the app in dev mode with hot reload (Vite + Tauri).

.DESCRIPTION
Tauri needs a devUrl for `tauri dev`, but a devUrl in tauri.conf.json also leaks into release
builds (the window then tries to load http://localhost:1420). This script writes a temporary
overlay config, runs tauri dev against it, then restores the tracked config.

Dev builds deliberately do NOT embed the requireAdministrator manifest - cargo cannot elevate
itself, so `tauri dev` would die with "os error 740". Run the release exe to test the real,
elevated pipeline.

.EXAMPLE
.\dev.ps1
#>
[CmdletBinding()]
param([switch]$Help)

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
$overlay = Join-Path $root 'src-tauri\tauri.dev.conf.json'

# Overlay config: same as the tracked one, plus the dev server URL.
$base = Get-Content (Join-Path $root 'src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json
$base.build | Add-Member -NotePropertyName devUrl -NotePropertyValue 'http://localhost:1420' -Force
$base.build.beforeDevCommand = 'pnpm run dev'
$base | ConvertTo-Json -Depth 12 | Set-Content -Path $overlay -Encoding UTF8

# MSVC toolchain (tauri dev still runs cargo).
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (Test-Path $vswhere) {
    $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($vsPath) {
        $msvc = Get-ChildItem (Join-Path $vsPath 'VC\Tools\MSVC') -Directory |
            Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
        $sdkLib = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10'
        $sdk = Get-ChildItem (Join-Path $sdkLib 'Lib') -Directory |
            Where-Object Name -Match '^10\.' | Sort-Object { [version]$_.Name } -Descending | Select-Object -First 1
        $env:Path = (@(
            (Join-Path $env:USERPROFILE '.cargo\bin'),
            (Join-Path $msvc.FullName 'bin\Hostx64\x64'),
            (Join-Path $sdkLib "bin\$($sdk.Name)\x64")
        ) -join ';') + ';' + $env:Path
        $env:LIB = (@(
            (Join-Path $msvc.FullName 'lib\x64'),
            (Join-Path $sdkLib "Lib\$($sdk.Name)\ucrt\x64"),
            (Join-Path $sdkLib "Lib\$($sdk.Name)\um\x64")
        ) -join ';')
        $env:INCLUDE = (@(
            (Join-Path $msvc.FullName 'include'),
            (Join-Path $sdkLib "Include\$($sdk.Name)\ucrt"),
            (Join-Path $sdkLib "Include\$($sdk.Name)\um"),
            (Join-Path $sdkLib "Include\$($sdk.Name)\shared")
        ) -join ';')
    }
}

Push-Location $root
try {
    Write-Host 'Starting tauri dev (overlay config: src-tauri\tauri.dev.conf.json)' -ForegroundColor Cyan
    $pnpm = Resolve-Tool 'pnpm' "$env:LOCALAPPDATA\hermes\tools\pnpm-*\pnpm.exe, $env:APPDATA\npm\pnpm.cmd, $env:ProgramFiles\nodejs\pnpm.cmd"
    & $pnpm exec tauri dev --config src-tauri\tauri.dev.conf.json
} finally {
    Pop-Location
    Remove-Item $overlay -ErrorAction SilentlyContinue
}
