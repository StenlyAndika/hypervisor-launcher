# Hypervisor Launcher

GUI replacement for `Hypervisor Launcher.cmd`: a launcher list where every game keeps its own
executable, plus the same kvc.exe DSE-bypass pipeline the .cmd performed — instead of editing
`set "loader=PBZ.exe"` each time.

**Tauri 2 · Rust · SvelteKit 2 · Svelte 5 (runes) · TypeScript · Vite 7 · Tailwind CSS 4**

## Build

```powershell
pnpm install         # once

.\build.ps1          # release build -> dist\ (two files)
```

`build.ps1` locates MSVC and the Windows SDK itself via `vswhere`, builds the frontend, builds
the Rust binary, copies both files into `dist\`, then verifies the manifest, the comctl32 v6
dependency and the embedded frontend before exiting.

| Switch | Effect |
|---|---|
| `-Clean` | wipe `src-tauri\target` and `dist` first (full rebuild) |
| `-SkipFrontend` | reuse the existing `build\` instead of re-running vite |

Output:

```
dist\Hypervisor-Launcher.exe    3.3 MB   UI compiled in, admin manifest, no runtime deps
dist\kvc.exe                    1.3 MB   copied from assets\, must sit next to the exe
```

Ship that folder as-is. Nothing else is read at runtime — no `build\`, no Node, no DLLs.

## Other scripts

```powershell
.\dev.ps1            # hot-reload dev (writes a temp tauri.dev.conf.json, deletes it on exit)
.\check.ps1          # svelte-check + vite build + cargo check
```

Dev builds skip the admin manifest on purpose: `cargo run` cannot elevate itself and would fail
with `os error 740`. Only the release exe requests administrator.

## Pipeline (mirrors the .cmd)

| # | Step | What happens |
|---|---|---|
| 1 | Core Isolation | reads `HypervisorEnforcedCodeIntegrity\Enabled`; aborts with the .cmd's error when Memory Integrity is on |
| 2 | MSI Afterburner | closes `MSIAfterburner.exe` if running (RTCore64 clashes with `kvc.sys`), restarts it afterwards |
| 3 | DSE off | `kvc.exe dse off` from its own directory, hidden, under a hard timeout |
| — | Launch | starts the exe with its args and working directory |
| — | Countdown | the .cmd's `Launching [n/3]` |
| 4 | DSE on | `kvc.exe dse on`, then MSI is restarted if it was running |

Everything streams into the Output panel next to the launcher list.

## Layout

```
assets/
  kvc.exe                      bundled bypass tool -> copied into dist\ by build.ps1
  reference/
    Hypervisor Launcher.cmd    the original script this app replaces (reference only)
```

## Notes on kvc.exe

- Prints **nothing** when stdout is piped — the **exit code** is the signal (`0` ok, `1` error).
- Blocks on a `Reboot now to complete DSE bypass? [Y/N]` prompt it ignores on piped stdin, so
  every call runs under a timeout and is force-killed.
- On HVCI systems the patch needs one reboot before it applies; the app says so instead of hanging.

## Where data lives

```
%APPDATA%\stenly\HypervisorLauncher\config\config.json
```

Launchers and pipeline settings, written atomically (temp file + rename).

## Layout

```
src/                      SvelteKit UI (one screen: launcher list + live output)
  lib/api.ts              typed IPC wrappers
  lib/store.svelte.ts     rune store (apps, log, status)
  lib/components/         Dashboard, AppCard, LogPanel, AppDialog, SettingsDrawer, Icon
src-tauri/
  app.manifest            requireAdministrator + comctl32 v6 (release only)
  src/commands.rs         IPC commands + launch pipeline
  src/kvc.rs              kvc.exe runner, Core Isolation, tasklist/taskkill, elevation check
  src/config.rs           persisted config
```
