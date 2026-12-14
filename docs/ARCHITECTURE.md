# AnyBind v0.5.0 architecture

## Stack and window lifecycle

The Windows engine uses Rust, Tauri v2 and `windows-sys`. Settings uses React 19, TypeScript, Vite, Tailwind CSS v4 and shadcn v4 `base-nova` primitives backed by `@base-ui/react`. The workspace store loads configuration, catalog and system status through typed Tauri commands. Settings applies the chosen theme to the document root and follows the system preference when selected.

Tauri starts with an empty window list. Normal launch or **Open Settings** from the tray creates a frameless WebView2 window. Closing Settings stops capture and destroys that window, releasing its WebView2 resources. Tray **Exit** shuts down the engine and restores Windows pointer speed. Starting with `--minimized` skips Settings creation.

## Threads and input processing

- The hook thread owns the low-level keyboard and mouse hooks, the Raw Input window and the foreground WinEvent listener. It detects the foreground PID and executable to resolve per-app rules. When AnyBind owns the foreground and capture is inactive, self-app bypass disables remapping for that window while preserving the stored global setting.
- The runtime indexes enabled single-input rules when the effective profile changes. Mouse buttons, scroll directions and HID identities use hash maps. Keyboard rules use a hash-map lookup by virtual key and extended flag, then check scan-code matches and wildcards in rule order within that bucket.
- Hook callbacks offer work to a bounded 256-entry channel using `try_send`. The action worker performs replay and other side effects. Ordinary remaps pass through when the queue is saturated. Committed replay and cleanup are retried in order, and queued remaps from a previous binding generation are dropped after reset.
- The macro worker supports `Once`, `WhileHeld` and `Toggle`. Cancellation releases keys and mouse buttons held by macro playback. Live recording receives input presses through `anybind://capture`. The UI uses their timestamps to insert delays between paired down/up steps. The step editor can express longer holds and overlaps explicitly.
- AnyBind tags its own simulated input and bypasses it in the hooks. The optional injected-event setting also ignores the Windows keyboard and mouse injected flags.

## Chords and recovery

The chord state machine waits for a secondary press and any additional held inputs. The most specific matching chord wins. A quick release resolves as a tap. Motion beyond the drag threshold or expiration of the hold timeout replays the original hold. Only a pending chord arms the 10 ms timer. Replay is queued to the worker so `SendInput` stays out of the low-level callbacks.

**Ctrl + Alt + Shift + Pause** passes through to Windows and queues an emergency disable. The worker saves the disabled configuration, restores pointer speed, updates the tray and emits `anybind://config-changed`. Settings reloads configuration and system status on that event.

The hidden Raw Input window registers for `WM_WTSSESSION_CHANGE`. Session lock clears held, swallowed, combo and capture state, stops macros and restores pointer speed. Unlock resolves the effective profile again. Hook teardown unregisters session notifications, removes the hooks and resets bindings.

Software DPI uses Windows pointer-speed values from 1 to 20. A held DPI Shift overrides the active stage temporarily. Disable, session lock and shutdown restore the original speed.

## Configuration and import

Configuration is saved through a temporary file and rename in `%APPDATA%\AnyBind`. A readable configuration with invalid JSON or an invalid active profile is moved to a timestamped corrupt backup. Binding UUIDs identify rules independently of user-facing names.

JSON import checks file size before parsing and limits input to 5 MiB. Preview applies the selected groups and reports counts and affected rule names. The user confirms before merge or overwrite. Imported `LaunchApp`, `WebLink`, `Email` and standalone `Left Click → Disable` rules are disabled. The backend rejects an enabled standalone left-click disable rule on save. The `allow_app_launch` setting defaults to false and gates executable, link and email actions at execution time.
