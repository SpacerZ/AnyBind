# AnyBind — Product Requirements Document (PRD)

## 1. Overview
**AnyBind** is a lightweight, driverless Windows 10/11 mouse and keyboard remapping and macro utility built with **Rust + Tauri v2**. It runs quietly in the background (~5–15 MB RAM idle when the settings window is closed) and removes the need to install heavy vendor-specific mouse/keyboard driver suites.

## 2. Target Platform & Constraints
- **OS**: Windows 10 / Windows 11 (x64).
- **Stack**: Rust + Tauri v2 (WebView2 for UI, destroyed on window close) + React + TypeScript + Tailwind CSS.
- **Resource Discipline**:
  - System Tray resident with `--minimized` startup support (skips creating WebView2 until opened).
  - Closing the settings window destroys the WebView to keep background RAM ~5–15 MB and ~0% CPU when idle.
  - Windows Registry `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` auto-startup toggle.
  - Optional "Run as Administrator" (UAC elevation) so hooks work inside elevated apps (e.g., Task Manager, admin tools).

## 3. Core Features
1. **Driverless Mouse & Keyboard Remapping**
   - Intercepts and remaps mouse buttons, 4-way scroll, standard keyboard keys, F13–F24, and extra HID buttons.
2. **Global & Per-App Control**
   - Master Global Enable/Disable toggle (accessible in UI & System Tray).
   - Per-App rules matched by executable path (`.exe`) with two modes: `Disable AnyBind in this app` or `Switch to Profile X`.
   - Running apps picker + `.exe` file browser.
3. **Smart Multi-Button Chording (Combos)**
   - Trigger on `Hold Trigger + Press Trigger` (e.g., Hold Right Mouse + Left Mouse -> Screenshot).
   - Smart passthrough:
     - If secondary trigger fires while primary is held: suppress both and run combo action.
     - If pointer moves beyond `drag_threshold_px` (default 6px): flush original button-down immediately for normal drag.
     - If primary is released before secondary trigger (and within tap/hold rules): replay original click.
4. **Exotic / Multi-Button Mouse Support (e.g., Logitech G502) & Software DPI**
   - Standard 5 mouse buttons + 4-way scroll + F13–F24.
   - **Raw Input HID Learn Mode** (`WM_INPUT` + `RegisterRawInputDevices`) to capture extra HID / Consumer / vendor-exposed buttons without vendor drivers.
   - **Software DPI Shift**: Adjust Windows pointer speed (`SPI_SETMOUSESPEED` across stages 1–20) for `DPI Stage Up`, `DPI Stage Down`, `DPI Cycle+`, `DPI Cycle-`, and `DPI Shift` (hold), restoring original OS pointer speed on disable/exit.
5. **Dual Input & Output Selection (Detect-by-Press + Categorized Picker)**
   - **Input**: Live Detect-by-Press (Single, Combo, Raw HID) OR Categorized Picker.
   - **Output**: Live Detect-by-Press OR Categorized Output Catalog covering:
     - **Mouse Actions**: Left Click, Right Click, Middle Click, Double Click, Scroll Up/Down/Left/Right, Forward, Backward, DPI Stage Up, DPI Stage Down, DPI Cycle+, DPI Cycle-, DPI Shift.
     - **Keyboard Remap**: Character (`A–Z`), Num & Symbol Keys (`0–9`, `-`, `=`, `[`, `]`, `\`, `;`, `'`, `,`, `.`, `/`, `` ` ``), Edit & Modifiers (`Tab`, `Space`, `Enter`, `Backspace`, `Delete`, `Insert`, `Esc`, `Caps Lock`, `Shift L/R`, `Ctrl L/R`, `Alt L/R`, `Win L/R`, `Menu`), Function (`F1–F24`), Keypad (`NumLock`, `Numpad 0–9`, `+`, `-`, `*`, `/`, `.`, `Enter`), Navigate (`Up/Down/Left/Right`, `Home`, `End`, `PageUp`, `PageDown`, `PrintScreen`, `ScrollLock`, `Pause`), System (`Sleep`, `Wake`, `Power`, `Task View`, `Volume/Display` etc.).
     - **Disable** (block input).
     - **Macro**: Select macro sequence + Repeat mode (`Once`, `WhileHeld`, `Toggle`), with live recording of real delays and editable steps.
     - **Profile**: Switch to specific profile or Cycle Next.
     - **Multimedia**: Play/Pause, Stop, Next Track, Prev Track, Volume Up, Volume Down, Mute.
     - **Web Browser**: Back, Forward, Refresh, Stop, Search, Favorites, Home.
     - **WebLink**: Open URL in default browser.
     - **Email**: Open default mail client (`mailto:`).
     - **Calculator**: Launch Windows Calculator (`calc.exe`).
     - **My Computer**: Open File Explorer (`explorer.exe`).
     - **Shortcut**: Custom key combination (modifiers + key) OR Launch Application (`.exe` + args).
6. **Selective Export / Import (Sync Between Machines)**
   - Export/Import `.json` bundle with selectable groups:
     - `MouseRules`
     - `KeyboardRules`
     - `ComboRules`
     - `Macros`
     - `PerAppRules`
     - `GeneralDpi`
   - Import supports **Merge** (preserve untouched items, merge by ID/dedup) or **Overwrite** (replace only the selected groups while keeping unselected groups intact).
7. **Bilingual UI**
   - Vietnamese (default) and English, switchable in Settings.
