# AnyBind — Implementation Plan

## Phase 1: Tauri v2 Scaffold & Rust Core Engine
- **Workspace**: `C:\Projects\AnyBind`
- **Deliverables**:
  - `package.json`, `tsconfig.json`, `vite.config.ts`, `index.html`, minimal `src/main.tsx` + `src/App.tsx`.
  - `src-tauri/Cargo.toml`, `build.rs`, `tauri.conf.json`, `capabilities/default.json`, valid `.ico` & `.png` icons.
  - `src-tauri/src/config/model.rs` & `storage.rs`: Complete `AppConfig`, `BindingRule`, `InputTrigger`, `OutputAction`, `MacroSequence`, `PerAppRule`, `DpiConfig`, `ExportBundle`, atomic JSON persistence, selective group export/import (`Merge` / `Overwrite`).
  - `src-tauri/src/catalog/mod.rs`: Full categorized Input & Output catalog.
  - `src-tauri/src/engine/`: `hooks.rs`, `raw_hid.rs`, `chord.rs`, `macro_runner.rs`, `dpi.rs`, `per_app.rs`, `actions.rs`, `mod.rs`.
  - `src-tauri/src/system/`: `startup.rs`, `admin.rs`, `tray.rs`, `mod.rs`.
  - `src-tauri/src/commands/mod.rs` & `src-tauri/src/lib.rs` / `main.rs`.
  - Unit tests (`cargo test`) covering `ChordStateMachine`, selective export/import, per-app rule resolution, and catalog completeness.

## Phase 2: Bilingual Frontend UI & Full Integration
- **Deliverables**:
  - `src/i18n/vi.ts` (default Vietnamese) & `src/i18n/en.ts` (English).
  - `src/types/anybind.ts` & `src/lib/tauri.ts`.
  - Full UI views: Sidebar (global toggle, profile selector, nav, admin badge), Bindings (list, filters, search, Binding Editor Modal with Detect-by-Press + Categorized Picker + Combo options), Macro Studio (live Record/Stop + step editor), Per-App Rules (running apps picker + `.exe` browser), Sync / Backup (group checkboxes + Merge/Overwrite import), Settings (language, startup, admin elevation, DPI stages).
  - End-to-end validation: `npm run build`, `cargo test`, `cargo build`.
