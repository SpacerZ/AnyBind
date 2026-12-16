use crate::{
    catalog::{self, CatalogData},
    config::{
        model::*,
        storage::{self, ImportPreview},
    },
    engine::{
        actions,
        hooks::{CaptureMode, EngineHandle},
        per_app::{self, RunningAppInfo},
    },
    system::{admin, startup, tray},
    AppState, EXITING,
};
use serde::Serialize;
use std::{fs, path::Path, ptr::{null, null_mut}, sync::atomic::Ordering};
use tauri::{AppHandle, State, WebviewWindow};
use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppConfig {
    let mut cfg = state.config();
    if let Ok(actual) = startup::is_enabled() {
        cfg.startup_enabled = actual;
    }
    cfg
}
#[tauri::command]
pub fn save_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: AppConfig,
) -> Result<(), String> {
    state.update_config(&app, |cfg| {
        *cfg = config;
        Ok(())
    })?;
    tray::sync_enabled(&app);
    Ok(())
}
#[tauri::command]
pub fn get_catalog() -> CatalogData {
    catalog::get_catalog()
}
#[tauri::command]
pub fn set_global_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), String> {
    state.update_config(&app, |cfg| {
        cfg.global_enabled = enabled;
        Ok(())
    })?;
    tray::sync_enabled(&app);
    Ok(())
}
#[tauri::command]
pub fn set_active_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    profile_id: String,
) -> Result<(), String> {
    state.update_config(&app, |cfg| {
        cfg.active_profile_id = profile_id;
        Ok(())
    })
}
#[tauri::command]
pub fn start_capture(engine: State<'_, EngineHandle>, mode: Option<CaptureMode>) {
    engine.start_capture(mode.unwrap_or_default());
}
#[tauri::command]
pub fn stop_capture(engine: State<'_, EngineHandle>) {
    engine.stop_capture();
}
#[tauri::command]
pub fn list_running_apps() -> Vec<RunningAppInfo> {
    per_app::list_running_apps()
}
#[tauri::command]
pub fn export_config_groups(state: State<'_, AppState>, groups: Vec<ExportGroup>) -> ExportBundle {
    storage::export_groups(&state.config(), &groups)
}
#[tauri::command]
pub fn import_config_groups(
    app: AppHandle,
    state: State<'_, AppState>,
    bundle: ExportBundle,
    selected_groups: Vec<ExportGroup>,
    mode: ImportMode,
) -> Result<AppConfig, String> {
    storage::validate_bundle(&bundle)?;
    state.update_config(&app, |cfg| {
        storage::import_groups(cfg, &bundle, &selected_groups, mode);
        Ok(())
    })?;
    tray::sync_enabled(&app);
    Ok(state.config())
}

#[tauri::command]
pub fn preview_import_file(
    state: State<'_, AppState>,
    path: String,
    selected_groups: Vec<ExportGroup>,
    mode: ImportMode,
) -> Result<ImportPreview, String> {
    let bundle = storage::read_import_bundle(Path::new(&path))?;
    Ok(storage::preview_import(
        &state.config(),
        &bundle,
        &selected_groups,
        mode,
    ))
}

#[tauri::command]
pub fn import_config_file(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    selected_groups: Vec<ExportGroup>,
    mode: ImportMode,
) -> Result<AppConfig, String> {
    let bundle = storage::read_import_bundle(Path::new(&path))?;
    import_config_groups(app, state, bundle, selected_groups, mode)
}

#[tauri::command]
pub fn export_config_file(
    state: State<'_, AppState>,
    path: String,
    groups: Vec<ExportGroup>,
) -> Result<(), String> {
    let bundle = storage::export_groups(&state.config(), &groups);
    let bytes = serde_json::to_vec_pretty(&bundle).map_err(|err| err.to_string())?;
    fs::write(path, bytes).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn minimize_or_close(window: WebviewWindow, close: Option<bool>) -> Result<(), String> {
    if close.unwrap_or(false) {
        window.close()
    } else {
        window.minimize()
    }
    .map_err(|err| err.to_string())
}
#[tauri::command]
pub fn set_startup_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), String> {
    state.set_startup(&app, enabled)
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    is_elevated: bool,
    startup_enabled: bool,
    global_enabled: bool,
}
#[tauri::command]
pub fn get_system_status(state: State<'_, AppState>) -> Result<SystemStatus, String> {
    Ok(SystemStatus {
        is_elevated: admin::is_elevated(),
        startup_enabled: startup::is_enabled().map_err(|err| err.to_string())?,
        global_enabled: state.config().global_enabled,
    })
}
#[tauri::command]
pub fn relaunch_as_admin(app: AppHandle) -> Result<(), String> {
    if !admin::is_elevated() {
        admin::relaunch_as_admin()?;
        EXITING.store(true, Ordering::Release);
        app.exit(0);
    }
    Ok(())
}
#[tauri::command]
pub fn test_dpi_stage(
    app: AppHandle,
    state: State<'_, AppState>,
    stage_index: usize,
) -> Result<(), String> {
    state.preview_dpi(app, stage_index)
}

#[tauri::command]
pub fn is_portable_mode() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let name_portable = exe
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.to_ascii_lowercase().contains("portable"));
    let has_uninstaller = exe
        .parent()
        .is_some_and(|dir| dir.join("uninstall.exe").exists());
    name_portable || !has_uninstaller
}

#[tauri::command]
pub fn prepare_for_update(
    state: State<'_, AppState>,
    engine: State<'_, EngineHandle>,
) -> Result<(), String> {
    EXITING.store(true, Ordering::Release);
    engine.shutdown();
    let _ = state.restore_dpi();
    Ok(())
}

#[tauri::command]
pub fn open_release_page(url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/SpacerZ/AnyBind/") {
        return Err("Invalid release URL".into());
    }
    let verb = actions::wide("open");
    let target = actions::wide(url);
    let rc = unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    if rc <= 32 {
        return Err(format!("ShellExecuteW failed with code {rc}"));
    }
    Ok(())
}
