# AnyBind v1.0.0

English | [Tiếng Việt](docs/README.vi.md)

AnyBind is a driverless mouse and keyboard remapper for Windows. It uses Rust and Tauri v2 for the native engine and React 19 for Settings.

- Remap mouse buttons, scroll directions and keyboard keys. Learn extra device buttons through Raw HID.
- Pick from built-in **Common Shortcuts** presets (Editing & Clipboard, Browser & Tabs, Window & OS) or create custom key chords.
- Build combos with several held inputs and a final press. Tune the drag threshold and hold timeout per binding.
- Record macro presses and their timing, and edit individual key, mouse and delay steps.
- Pause remapping or select a profile for a foreground application. Configure software DPI stages and temporary DPI Shift through Windows pointer speed.
- Preview and selectively import or export rules, macros, per-app settings and general settings as JSON. Imported app, link and email actions start disabled.
- Use Settings in Vietnamese or English, with light, dark or system appearance. Hardware, key and output names use English.
- Built-in **Auto Update** via GitHub Releases: 1-click Ed25519-signed updates for NSIS installations (`-setup.exe`), or direct release download links for Portable and MSI builds.

Closing Settings destroys its WebView2 window. The engine stays in the notification area until you choose **Exit** from the tray menu. Press **Ctrl + Alt + Shift + Pause** to disable remapping and restore Windows pointer speed.

## Development

On Windows, install Rust with the MSVC toolchain, the Visual Studio C++ Build Tools and Windows SDK, Node.js 22.16 or later, and the WebView2 Runtime. Run from the repository root.

```powershell
npm ci
npm run tauri dev
```

Validate the frontend and run Rust unit tests.

```powershell
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```

Build a release installer with `npx tauri build --ignore-version-mismatches`. Tauri writes bundles under `src-tauri/target/release/bundle/` by default.

Configuration lives at `%APPDATA%\AnyBind\config.json`. Use **Sync** to export a selective backup. See [Architecture](docs/ARCHITECTURE.md) for the engine and UI design.

## Known Limitations

- Windows User Interface Privilege Isolation (UIPI) can prevent AnyBind from injecting input into an elevated application when AnyBind is running at standard privilege.
- Kernel-mode anti-cheat and protected applications may ignore or block user-mode hooks and simulated input.
- AnyBind does not write profiles to onboard mouse hardware memory. Rules run while the Windows engine is active.
- Input hooks and remapping do not operate on the UAC or other secure desktops.
- Software DPI changes Windows pointer speed. Physical sensor DPI remains controlled by the device or its vendor software.
