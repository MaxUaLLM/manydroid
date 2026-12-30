<div align="center">

# DroidGame

**Lightweight, high-performance Android 11 runtime for Windows and Linux — built for 3D games and multi-instance workflows.**

[![Build Linux & Windows](https://github.com/Witnull/droidgame/actions/workflows/test.yml/badge.svg)](https://github.com/Witnull/droidgame/actions/workflows/test.yml)
[![Latest Release](https://img.shields.io/github/v/release/Witnull/droidgame?include_prereleases&label=download)](https://github.com/Witnull/droidgame/releases/tag/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux-blue)](#quick-start)
[![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0-orange)](LICENSE)

No virtual machines. No Hyper-V or BIOS virtualization required. An idle device uses ~5 MB of RAM and boots in a fraction of a second, while Game Mode unlocks discrete GPU acceleration and multi-threaded ARM64 JIT execution.

[Quick Start](#quick-start) · [Features](#features) · [Gaming & CLI](#gaming--cli) · [Multi-Device & MCP](#multi-device-manydroid--mcp) · [Limitations](#limitations)

</div>

---

## Showcase

<div align="center">

https://github.com/user-attachments/assets/051a0af8-fe4a-4d04-8b74-9087cb977ffa

</div>

<table align="center">
  <tr>
    <td align="center" width="50%">
      <img src="assets/demo.png" alt="Dislyte battle running inside Tinydroid game mode on Windows" height="520">
      <br>
      <sub><b>Game Mode</b> — 3D gaming on Windows with discrete GPU &amp; multi-core JIT</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/demo-ui.png" alt="Lightweight native Windows UI running at 5 MB RAM with compact SVG toolbar" height="520">
      <br>
      <sub><b>Native Desktop UI</b> — ~5 MB idle RAM with compact collapsible Lucide SVG toolbar</sub>
    </td>
  </tr>
</table>

---

## Features

- **Native Speed, Zero VM Overhead** — Runs ARM64 Android apps directly through a custom Dalvik/ART VM and x86-64 JIT, similar to how Wine runs Windows applications.
- **Built for 3D Games** — Automatic discrete GPU selection (NVIDIA Optimus / AMD Switchable), OpenGL ES host acceleration, multi-threaded native execution, generous game-mode heap limits, and built-in keymap presets (`moba`, `racing`, `rpg`) plus an interactive on-screen keymap editor.
- **Lean Google Services Compatibility** — Minimal, telemetry-free GMS/Firebase compatibility layer (`com.google.android.gms`, `com.android.vending`) so games that check for Google Play Services launch cleanly without Play Store bloat.
- **Broad Package Support** — Drag-and-drop or install `.apk`, `.xapk`, `.apks`, `.apkm`, `.apk+`, and split `.zip` bundles directly, with API 34+ manifest compatibility.
- **Compact Native & Web UI** — Clean bottom navigation and collapsible right-hand SVG toolbar (APK picker, keymap editor, rotate, mute, screenshot, network toggle, FPS & game mode settings, fullscreen, and optional smooth UI animations).
- **Smooth Auto-Updates** — Built-in update check against the latest GitHub build with clean, zero-residue replacement on restart.
- **Multi-Instance Shelf & AI Agent MCP** — Run dozens of isolated Android instances side by side in a browser tab with synchronized input, snapshots, templates, per-device ADB ports, and an MCP server.

---

## Quick Start

### Download Prebuilt Packages

Prebuilt binaries for **Windows 10/11 (x86-64)** and **Linux (x86-64, glibc 2.35+)** are published automatically on every push:

1. Download the archive for your OS from the [**Latest Build Release**](https://github.com/Witnull/droidgame/releases/tag/latest).
2. Extract the entire archive to a folder (keep `image/` beside `tinydroid` / `manydroid`).
3. Launch:
   - **Single native device (Windows):** double-click `tinydroid.exe` and drag-and-drop any `.apk` / `.xapk` onto the window.
   - **Multi-device manager (Windows & Linux):** run `manydroid` and open `http://localhost:9100`.

### Build from Source

On Linux with Rust, Clang, `lld`, and Python 3 installed:

```sh
git clone https://github.com/Witnull/droidgame.git
cd droidgame
tools/package.sh out linux windows
```

This downloads the base system image (~36 MB), rebuilds `tinydroid.dex` if `javac` and Android `d8` are available, and outputs ready-to-run packages under `out/`. See [docs/manager.md](docs/manager.md#building) for detailed build instructions.

---

## Gaming & CLI

Launch `tinydroid` directly from the terminal for full control over rendering, orientation, controls, and networking:

```sh
tinydroid.exe game.xapk --game --force-landscape --keymap moba --fps 60
```

| Flag | Description |
| :--- | :--- |
| `--game` / `--no-game` | Force game mode on (expanded heap, 60+ FPS pacing, no memory compression) or off |
| `--force-landscape` | Lock device orientation to landscape even for portrait-declared activities |
| `--keymap <preset>` | Apply a built-in keyboard preset (`moba`, `racing`, `rpg`) when no custom map exists |
| `--fps <N \| dynamic>` | Target frame rate (`30`, `60`, `90`, `120`, or `dynamic`) |
| `--gl <auto \| gpu \| cpu>` | Choose host GPU or software OpenGL ES renderer |
| `--serve <PORT>` | Stream the screen and controls to a local web browser |
| `--proxy <URL>` | Route traffic through an HTTP proxy (`http://user:pass@host:port`) |
| `--adb [PORT]` | Expose an ADB server on the given port (default `5555`) |
| `--share <DIR>` | Mount a host directory inside Android at `/sdcard/Computer` |
| `--no-telemetry` | Disable optional diagnostic statistics |

**Shortcuts:** `F11` / `Alt+Enter` fullscreen · `F10` FPS overlay · `Ctrl+R` rotate · `Ctrl+Shift+F9` keymap editor.

---

## Multi-Device (`manydroid`) & MCP

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/wall-dark.png">
  <img src="docs/images/wall-light.png" alt="Manydroid browser shelf managing multiple Android devices side by side">
</picture>

Manage fleets of devices from the web UI (`http://localhost:9100`), CLI, ADB, or an AI agent via MCP:

```sh
manydroid new 5 --name farm size=720x1280
manydroid start all
manydroid install app.xapk --to all
manydroid template farm-1 base
manydroid new 20 --from base
```

Connect any MCP-compatible client (`claude`, Cursor, etc.) via stdio or HTTP (`http://localhost:9100/mcp`):

```json
{
  "mcpServers": {
    "manydroid": {
      "command": "/path/to/manydroid",
      "args": ["mcp"]
    }
  }
}
```

See [docs/manager.md](docs/manager.md) for the complete CLI and MCP tool reference.

---

## Footprint

Measured on Linux (resident memory):

| Workload | Memory / Startup |
| :--- | :--- |
| Idle home screen (single device) | ~5 MB RAM |
| 20 idle devices together | ~102 MB RAM (~0.2 s startup) |
| Lightweight productivity apps | 9–13 MB each |
| Lightweight OpenGL games (2048) | 60–76 MB each |
| Heavy 3D Unity / Unreal games | Scales with game assets & textures |

---

## Limitations

- **Android 11 / ARM64-only** — 32-bit-only (`armeabi-v7a`) native libraries, camera, and Bluetooth are not supported.
- **No Play Integrity / SafetyNet** — The built-in GMS layer is intentionally minimal and telemetry-free; banking apps and games requiring certified Google Play Integrity or kernel anti-cheat will not pass attestation.
- **HTTP Proxy Only** — UDP/QUIC traffic does not traverse HTTP proxies.

---

## Credits & License

Built on [Tinydroid](https://github.com/zhinea/tinydroid) and [Manydroid](https://github.com/MaxUaLLM/manydroid). Please report issues specific to this fork in [this repository's issue tracker](https://github.com/Witnull/droidgame/issues) rather than upstream.

Licensed under [PolyForm Noncommercial 1.0.0](LICENSE). Personal, educational, and other noncommercial use is free; commercial licensing details and third-party attributions are in [NOTICE](NOTICE).

*Android is a trademark of Google LLC. This project is not affiliated with or endorsed by Google.*
