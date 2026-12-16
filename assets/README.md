# assets/

Files the build needs but does not generate.

| File | Purpose |
|---|---|
| `kvc.exe` | The DSE-bypass tool the app drives. `build.ps1` copies it into `dist/` so the shipped pair is complete. |
| `reference/Hypervisor Launcher.cmd` | The original batch script. Kept only as the behavioural reference — the app mirrors its pipeline step for step. |

`dist/` must contain `Hypervisor-Launcher.exe` and `kvc.exe` side by side; the app
auto-detects `kvc.exe` from its own folder, from `assets/` during development, or from
the path set in Settings.
