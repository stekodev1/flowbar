# Flowbar

Minimalist, native-feel Windows 11 taskbar replacement and Spotlight launcher written in Rust with DirectComposition, Direct2D, and DirectWrite.

## Highlights

- **Integrated 48px Dark Taskbar (`Split` layout by default)** — 100% opaque matte-dark dock across all monitors, flush with maximized windows, zero hover lift or bouncy animations, crisp native app icons (no circular frames), and Windows-style hover live DWM previews (`380ms` dwell).
- **Compact System & GPU Telemetry** — Live CPU, NVIDIA GPU (via direct `nvml.dll` — usage %, VRAM, temp °C), RAM, Disk, and Network in one compact right-side capsule, each opening full interactive popovers (top processes, VRAM bar, live charts, disk space).
- **Auto-Hiding Media Pill** — Inline media player with album art, title, and direct Prev / Play-Pause / Next controls; supports Windows SMTC (ignoring noisy non-media sessions) plus a direct Spotify window fallback for VoiceMeeter setups, staying visible for 45 seconds after pausing and hiding cleanly when idle.
- **Home, Quick Settings & Native System Tray** — Clock/date opens Home (Focus timer, Stash, To-do, Calendar); compact `^` tray list forwards right-clicks directly to each app's native Windows context menu and dismisses cleanly on outside click; zero taskbar bell icon or notification interruptions.
- **Compact Start (`Win`) & Spotlight (`Win + Space`)** — Pressing `Win` opens the minimalist 5-column Start menu with inline search directly above the Windows 11 logo; pressing `Win + Space` opens a floating upper-middle Spotlight launcher without triggering Start or the Windows language switcher.
- **Screenshot-Safe & Instant Boot** — Excludes screenshot tools from fullscreen auto-hide, hides the native Windows taskbar immediately on startup, and `--install` configures zero-delay user logon startup (`StartupDelayInMSec = 0`).

## Build & Install

Requires Rust on Windows 10/11 x64:

```powershell
cargo test --workspace --locked
cargo build --release --locked -p smooth-shell
.\target\release\flowbar.exe --install
```

### CLI Options

- `flowbar` — Start Flowbar and replace the Windows taskbar
- `flowbar --try` — Preview beside the Windows taskbar
- `flowbar --quit` — Cleanly stop the running instance
- `flowbar --restore` — Restore the native Windows taskbar immediately
- `flowbar --install` — Install to `%LOCALAPPDATA%\Programs\Flowbar` with zero-delay logon startup
- `flowbar --uninstall` — Uninstall and restore the native Windows taskbar

## License

Licensed under the [GNU General Public License v3.0](LICENSE). Derived from [fursonek/smooth](https://github.com/fursonek/smooth).
