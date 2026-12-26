<div align="center">

# Flowbar

**A minimalist, hardware-accelerated Windows 11 taskbar, live telemetry dock, and Spotlight launcher built in Rust.**

[![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?style=flat-square&logo=windows11&logoColor=white)](https://github.com/stekodev1/flowbar/releases)
[![Rust](https://img.shields.io/badge/Rust-DirectComposition%20%2F%20Direct2D-orange?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Release](https://img.shields.io/github/v/release/stekodev1/flowbar?style=flat-square&color=6ea8fe)](https://github.com/stekodev1/flowbar/releases)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue?style=flat-square)](LICENSE)

<br/>

![Flowbar Preview](docs/flowbar-hero.svg)

</div>

---

## Highlights

| Module | What it does |
| :--- | :--- |
| **Native Windows 11 Dock** | Replaces the stock taskbar cleanly with instant logon startup, multi-monitor support, DWM hover window previews, and native tray right-click menus. |
| **Architectural UI** | Matte obsidian-graphite palette, crisp `1px` hairline borders, squircle geometry, and `#6ea8fe` ice-blue accents rendered directly via DirectComposition & Direct2D. |
| **Live Telemetry & NVML GPU** | CPU, RAM, Disk, Network throughput, and NVIDIA GPU load, temperature, **VRAM usage**, and **Power Draw (Watts)** via `nvml.dll` — with smart thermal/load tinting and zero external drivers. |
| **Spotlight (`Win + Space`)** | Instant floating search for apps, files, web shortcuts, inline calculator, category badges, and quick commands (`kill <app>`, `lock`, `sleep`, `restart`, `> command`). |
| **Home & Quick Settings** | Click the clock for Focus timer, clipboard/screenshot Stash, To-do list, and calendar. Scroll the mouse wheel on Status to adjust volume inline. |
| **Auto Media Pill** | Appears automatically when music or video plays (SMTC + direct Spotify desktop fallback, compatible with VoiceMeeter routing) with inline playback controls. |

## Performance

Built for daily use with minimal footprint (measured on Windows 11 Pro, 3 monitors):

| Metric | Measurement |
| :--- | ---: |
| **Release binary** | `~3.5 MB` (single `.exe`, zero runtime dependencies) |
| **Private RAM (idle)** | `~52 MB` |
| **Working Set RAM (idle)** | `~103 MB` |
| **Idle CPU (3s avg)** | `~0.6%` |

## Installation

### Option 1 — Download Prebuilt Binary
Grab the latest `flowbar-x86_64.exe` from [**Releases**](https://github.com/stekodev1/flowbar/releases) and install it with one command:

```powershell
.\flowbar-x86_64.exe --install
```

### Option 2 — Build from Source
Requires [Rust](https://rustup.rs/) (stable toolchain):

```powershell
git clone https://github.com/stekodev1/flowbar.git
cd flowbar
.\install.ps1
```

`install.ps1` compiles `flowbar.exe` in `--release`, installs it to `%LOCALAPPDATA%\Programs\Flowbar`, enables instant logon startup, and launches Flowbar cleanly.

### Uninstall
To remove Flowbar and restore the native Windows taskbar immediately:

```powershell
& "$env:LOCALAPPDATA\Programs\Flowbar\flowbar.exe" --uninstall
```

## Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Win` | Open compact Start menu with inline search |
| `Win + Space` | Open floating Spotlight launcher |
| `Mouse Wheel` on Status | Adjust system volume inline |
| `Right Click` on Tray Icon | Native application context menu |

## Workspace Architecture

```text
flowbar/
├── crates/
│   ├── core/       # Config (TOML), layout engine, calendar, calculator, search, i18n
│   ├── shapes/     # Obsidian palette, typography, vector shapes & glyphs
│   ├── motion/     # Springs & reduced-motion transitions
│   ├── compose/    # DirectComposition / Direct2D glass compositor & DWM thumbnails
│   ├── platform/   # Win32 taskbar hook, windows, tray, audio, SMTC/Spotify, stats & NVML
│   └── shell/      # Event loop, hotkeys, Spotlight commands, and UI views
├── docs/           # Vector showcase artwork
└── install.ps1     # One-command release build & install
```

## License

Licensed under the [GNU General Public License v3.0](LICENSE).
