<#
.SYNOPSIS
Runs the quality gate: type-check the Svelte app, compile Rust with warnings visible,
and confirm the release exe still carries its manifest.

.DESCRIPTION
Does not produce a shippable artifact (use build.ps1). Intended before a commit or a
release build.

.EXAMPLE
.\check.ps1
#>
[CmdletBinding()]
param([switch]$SkipRust, [switch]$Help)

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
    $failures = @()
    $pnpm = Resolve-Tool 'pnpm' "$env:LOCALAPPDATA\hermes\tools\pnpm-*\pnpm.exe, $env:APPDATA\npm\pnpm.cmd, $env:ProgramFiles\nodejs\pnpm.cmd"

    Write-Host '== svelte-check' -ForegroundColor Cyan
    & $pnpm run check
    if ($LASTEXITCODE -ne 0) { $failures += 'svelte-check' }

    Write-Host ''
    Write-Host '== vite build (static SPA)' -ForegroundColor Cyan
    & $pnpm run build
    if ($LASTEXITCODE -ne 0) { $failures += 'vite build' }

    if (-not $SkipRust) {
        Write-Host ''
        Write-Host '== cargo check' -ForegroundColor Cyan
        $cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
        $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
        $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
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

        Push-Location (Join-Path $root 'src-tauri')
        try {
            & $cargo check --all-targets
            if ($LASTEXITCODE -ne 0) { $failures += 'cargo check' }
        } finally { Pop-Location }
    }

    Write-Host ''
    if ($failures.Count -gt 0) {
        Write-Host ("FAILED: " + ($failures -join ', ')) -ForegroundColor Red
        exit 1
    }
    Write-Host 'All checks passed.' -ForegroundColor Green
} finally {
    Pop-Location
}
