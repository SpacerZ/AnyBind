<div align="center">

# AnyBind

**Lightweight, driverless mouse & keyboard remapper, multi-step chord & macro utility for Windows 10/11.**

English | [Tiếng Việt](docs/README.vi.md)

[![Latest Release](https://img.shields.io/github/v/release/SpacerZ/AnyBind?style=flat-square&color=indigo)](https://github.com/SpacerZ/AnyBind/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/SpacerZ/AnyBind/total?style=flat-square&color=emerald)](https://github.com/SpacerZ/AnyBind/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20(x64)-blue?style=flat-square)](https://github.com/SpacerZ/AnyBind/releases/latest)
[![Build & Release](https://img.shields.io/github/actions/workflow/status/SpacerZ/AnyBind/release.yml?branch=master&style=flat-square)](https://github.com/SpacerZ/AnyBind/actions)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)

<br />

![AnyBind Main Window](docs/images/screenshot-en.png)

</div>

---

## Download & Install

Get the latest Windows (x64) build from **[GitHub Releases](https://github.com/SpacerZ/AnyBind/releases/latest)**:

| Package | Best for | Auto Update |
| --- | --- | --- |
| **`AnyBind_<ver>_x64-setup.exe`** *(Recommended)* | Everyday installation (NSIS) | Yes — 1-click Ed25519-signed updates inside the app |
| **`AnyBind_<ver>_x64_portable.exe`** | Run anywhere without installing | Notifies & links directly to the latest release |
| **`AnyBind_<ver>_x64_en-US.msi`** | MSI enterprise / Windows Installer | Notifies & links directly to the latest release |

---

## Why AnyBind?

Many gaming mice and keyboards require heavy vendor suites (such as Logitech G HUB or Razer Synapse) just to remap a side button or bind a simple shortcut. **AnyBind** replaces them with a fast, open-source native Windows engine:

- **Ultra-lightweight background footprint**: Closing Settings destroys the WebView2 window completely. AnyBind stays in the System Tray using only **~5–12 MB RAM** and zero background timers when idle.
- **No vendor driver required**: Works across any standard mouse or keyboard, plus Raw HID learning for extra buttons (e.g. multi-button mice like G502).
- **Multi-step Chording**: Hold one or more buttons and press another to trigger an action (e.g. `Right Click + Left Click → PrintScreen`, `Mouse X1 + Left Click → Ctrl + C`), with tunable `dragThresholdPx` and `holdTimeoutMs` so normal clicks and drags still feel natural.

## Key Features

- **Mouse & Keyboard Remapping**: Remap mouse buttons (`Left`, `Right`, `Middle`, `X1`, `X2`), 4-way scroll, and keyboard keys (including `F13–F24`) to mouse actions, keys, shortcuts, multimedia, system actions, macros, or `Disable`.
- **Common Shortcuts Presets**: Ready-to-pick shortcuts organized into **Editing & Clipboard** (`Copy`, `Paste`, `Paste Plain Text`, `Undo`, `Clipboard History`...), **Browser & Tabs**, and **Window & OS**, alongside custom `Key chord` capture.
- **Raw HID Learn Mode**: Captures device-specific usages (`WM_INPUT` + `HidP_GetUsagesEx`) for extra hardware buttons beyond standard 5-button Windows mouse events.
- **Macro Sequencer**: Live-record or manually edit key down/up, mouse down/up, and millisecond delays, then bind with `Once`, `WhileHeld`, or `Toggle` playback modes.
- **Per-App Profiles**: Automatically pause remapping or switch profiles when a specific app enters the foreground (`SetWinEventHook`, event-driven without polling).
- **Software DPI Stages & DPI Shift**: Configure pointer speed stages (`1..=20`) and hold-to-shift precision; automatically restores the original Windows pointer speed when paused, locked, or exited.
- **Selective Sync (Export / Import)**: Export and import individual groups (`Mouse`, `Keyboard`, `Combo`, `Macros`, `Per-App`, `General & DPI`) as JSON with `Merge` / `Overwrite` modes and a change preview before applying.
- **Built-in Auto Update**: Checks GitHub Releases automatically on launch and from the title bar, verifying NSIS updates with **Ed25519** signatures.
- **Bilingual & Theme-ready**: Vietnamese and English UI chrome (with standard English hardware/output names like `PrintScreen`, `Backspace`, `Left Click`, `Play/Pause`) plus Light, Dark, and System themes.

## Safety & Fail-safes

- **Emergency Panic Hotkey (`Ctrl + Alt + Shift + Pause`)**: Checked before every rule and never remapped; immediately disables `globalEnabled`, releases all held inputs, and restores Windows pointer speed.
- **Self-window Bypass**: Hooks pause automatically while the AnyBind window is focused (unless listening for an input) so you never lock yourself out while editing rules.
- **Left Click Protection**: Blocks creating or enabling standalone `Left Click → Disable` rules.
- **Import Sandboxing**: `allowAppLaunch` is disabled (`false`) by default; any imported `LaunchApp`, `WebLink`, or `Email` rule is forced disabled (`enabled = false`) and flagged in the import preview.
- **Corrupt Config Recovery**: Invalid `%APPDATA%\AnyBind\config.json` files are backed up to `config.json.corrupt.<timestamp>.bak` before resetting defaults.

## Quick Start

1. Download and run **`AnyBind_<ver>_x64-setup.exe`** (or `_portable.exe`).
2. Click **Add binding** → use **Listen** (or **Learn Raw HID**) to capture an input, or click **Add hold step** to build a multi-step combo.
3. Choose an output from **Common Shortcuts**, **Mouse Actions**, **Keyboard Remap**, **Multimedia**, **Macro**, or **Shortcut**, then click **Save**.
4. Close the window anytime — AnyBind keeps running silently in the System Tray.

## Known Limitations

- **UIPI / Elevated Windows**: Windows blocks standard-privilege processes from injecting input into Administrator windows. Use **Relaunch as Admin** in the sidebar if you need remapping inside elevated apps.
- **UAC / Secure Desktop**: Windows does not allow user-mode low-level hooks on UAC prompts or the lock screen.
- **Onboard Mouse Memory**: Hardware-only buttons handled inside mouse firmware (without sending HID/OS events to Windows) cannot be seen by user-mode software.
- **Fullscreen Games / Anti-cheat**: Kernel-level anti-cheat systems may block simulated input from `SendInput` or `WH_KEYBOARD_LL` / `WH_MOUSE_LL`.
- **Software DPI**: Adjusts Windows pointer speed (`SPI_SETMOUSESPEED`); physical sensor DPI remains controlled by your mouse hardware or vendor software.

## Development & Build

Built with **Rust + Tauri v2 + React 19 + shadcn v4 (`base-nova`, `@base-ui/react`) + Tailwind CSS v4**.

Prerequisites on Windows: Rust (MSVC toolchain), Visual Studio C++ Build Tools + Windows SDK, Node.js 22+, and WebView2 Runtime.

```powershell
npm ci
npm run tauri dev
```

Run Rust unit tests and type-check / build the frontend:

```powershell
cargo test --manifest-path src-tauri/Cargo.toml
npm run build
```

Build release installers (`src-tauri/target/release/bundle/`):

```powershell
npx tauri build --ignore-version-mismatches
```

User configuration is stored at `%APPDATA%\AnyBind\config.json`. See [Architecture](docs/ARCHITECTURE.md) for engine internals.

## License

Licensed under the [MIT License](LICENSE).
