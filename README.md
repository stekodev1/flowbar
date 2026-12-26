<div align="center">

# Flowbar

**Minimalist, hardware-accelerated Windows 11 taskbar replacement, live system telemetry dock, and Spotlight launcher built in Rust.**

[![Windows 11](https://img.shields.io/badge/Windows-11-0078D4?style=for-the-badge&logo=windows11&logoColor=white)](https://github.com/stekodev1/flowbar/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-Direct2D%20%2F%20DirectComposition-F74C00?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Latest Release](https://img.shields.io/github/v/release/stekodev1/flowbar?style=for-the-badge&color=6ea8fe)](https://github.com/stekodev1/flowbar/releases/latest)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-1f2937?style=for-the-badge)](LICENSE)

<br/>

[![Download Flowbar for Windows 11](https://img.shields.io/badge/⬇%20Download%20Flowbar%20(.exe)-6ea8fe?style=for-the-badge&labelColor=11141c&color=6ea8fe)](https://github.com/stekodev1/flowbar/releases/latest/download/flowbar-x86_64.exe)
&nbsp;
[![View All Releases](https://img.shields.io/badge/View%20Releases%20%26%20SHA--256-161a24?style=for-the-badge&color=161a24)](https://github.com/stekodev1/flowbar/releases)

<br/>

![Flowbar Preview](docs/flowbar-hero.svg)

</div>

---

## Download & Install

> **Requirements:** Windows 11 (x64) · Single `~3.5 MB` standalone binary · Zero external runtimes or drivers required.

### Option 1 — One-Line PowerShell Install *(Recommended)*

Downloads the latest release, automatically verifies its **SHA-256** checksum, installs Flowbar to `%LOCALAPPDATA%\Programs\Flowbar`, and enables instant logon startup:

```powershell
irm https://raw.githubusercontent.com/stekodev1/flowbar/main/get.ps1 | iex
```

### Option 2 — Direct `.exe` Download

1. Download [**`flowbar-x86_64.exe`**](https://github.com/stekodev1/flowbar/releases/latest/download/flowbar-x86_64.exe) from the [latest release](https://github.com/stekodev1/flowbar/releases/latest).
2. Run `--install` from PowerShell (or launch it directly to try it first):

```powershell
.\flowbar-x86_64.exe --install
```

### Option 3 — Build from Source

Requires the [Rust](https://rustup.rs/) stable toolchain:

```powershell
git clone https://github.com/stekodev1/flowbar.git
cd flowbar
.\install.ps1
```

<details>
<summary><strong>Uninstall &amp; Portable Mode</strong></summary>

<br/>

**Uninstall cleanly** (removes startup entry and restores the native Windows taskbar immediately):

```powershell
& "$env:LOCALAPPDATA\Programs\Flowbar\flowbar.exe" --uninstall
```

**Portable mode:** set `FLOWBAR_HOME` to any folder before launching `flowbar.exe` to keep `config.toml` and state self-contained.

</details>

---

## Highlights

| Module | What it does |
| :--- | :--- |
| **Native Windows 11 Dock** | Replaces the stock taskbar cleanly with instant logon startup, multi-monitor support, DWM hover window previews, and native tray right-click menus. |
| **Architectural UI** | Matte obsidian-graphite palette, crisp `1px` hairline borders, squircle geometry, and `#6ea8fe` ice-blue accents rendered via DirectComposition & Direct2D. |
| **Live Telemetry & NVML GPU** | CPU, RAM, Disk, Network throughput, and NVIDIA GPU load, temperature, **VRAM usage**, and **Power Draw (Watts)** via `nvml.dll` — with smart thermal/load tinting and zero extra drivers. |
| **Spotlight (`Win + Space`)** | Instant floating search for apps, files, web shortcuts, inline calculator, category badges, and quick commands (`kill <app>`, `lock`, `sleep`, `restart`, `> command`). |
| **Home & Quick Settings** | Click the clock for Focus timer, clipboard/screenshot Stash, To-do list, and calendar. Scroll the mouse wheel on Status to adjust system volume inline. |
| **Auto Media Pill** | Appears automatically when music or video plays (SMTC + direct Spotify fallback, compatible with VoiceMeeter routing) with inline playback controls. |

## Performance

Built for always-on daily use with minimal footprint (measured on Windows 11 Pro, 3 monitors):

| Metric | Measurement |
| :--- | ---: |
| **Binary size (`--release`)** | `~3.5 MB` standalone `.exe` |
| **Private RAM (idle)** | `~52 MB` |
| **Working Set RAM (idle)** | `~103 MB` |
| **Idle CPU (3s avg)** | `~0.6%` |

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
├── get.ps1         # One-line binary installer with SHA-256 verification
└── install.ps1     # One-command build-from-source installer
```

## License

Licensed under the [GNU General Public License v3.0](LICENSE).
