mod catalog;
mod commands;
mod config;
mod engine;
mod system;

use config::{
    model::{AppConfig, MouseOutput, OutputAction},
    storage,
};
use engine::{
    actions,
    dpi::{self, DpiManager},
    hooks::EngineHandle,
};
use std::{
    io,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::Duration,
};
use system::{startup, tray};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};

static EXITING: AtomicBool = AtomicBool::new(false);

struct StateData {
    config: AppConfig,
    dpi_shift: bool,
    effective_enabled: bool,
    preview_id: u64,
}
pub(crate) struct AppState {
    data: Mutex<StateData>,
    dpi: DpiManager,
}
impl AppState {
    fn new(config: AppConfig) -> io::Result<Self> {
        Ok(Self {
            data: Mutex::new(StateData {
                config,
                dpi_shift: false,
                effective_enabled: false,
                preview_id: 0,
            }),
            dpi: DpiManager::new()?,
        })
    }
    pub(crate) fn config(&self) -> AppConfig {
        self.data.lock().unwrap().config.clone()
    }
    pub(crate) fn restore_dpi(&self) -> io::Result<()> {
        self.dpi.restore()
    }
    fn apply_dpi(&self, data: &StateData) -> io::Result<()> {
        if !data.config.global_enabled || !data.effective_enabled || EXITING.load(Ordering::Acquire)
        {
            self.dpi.restore()
        } else if data.dpi_shift {
            self.dpi.apply(data.config.dpi.shift_speed)
        } else {
            self.dpi.apply_stage(&data.config.dpi)
        }
    }
    pub(crate) fn update_config(
        &self,
        app: &AppHandle,
        edit: impl FnOnce(&mut AppConfig) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut data = self.data.lock().unwrap();
        let before = &data.config;
        let mut next = before.clone();
        edit(&mut next)?;
        storage::validate_profiles(&next)?;
        validate_bindings(&next)?;
        if !matches!(next.language.as_str(), "vi" | "en")
            || !matches!(next.theme.as_str(), "system" | "dark" | "light")
            || next.dpi.stages.is_empty()
            || next.dpi.current_stage_index >= next.dpi.stages.len()
            || !next
                .dpi
                .stages
                .iter()
                .chain([&next.dpi.shift_speed])
                .all(|speed| (1..=20).contains(speed))
        {
            return Err("Configuration language, theme or DPI stages are invalid".into());
        }
        let update_startup = before.startup_enabled != next.startup_enabled;
        let previous_startup = if update_startup {
            let previous = startup::is_enabled().unwrap_or(before.startup_enabled);
            startup::set_enabled(next.startup_enabled).map_err(|err| err.to_string())?;
            Some(previous)
        } else {
            None
        };
        if let Err(error) = storage::save_config(&next) {
            if let Some(previous) = previous_startup {
                startup::set_enabled(previous)
                    .map_err(|rollback| format!("{error}. Startup rollback failed: {rollback}"))?;
            }
            return Err(error);
        }
        let refresh = before.global_enabled != next.global_enabled
            || before.active_profile_id != next.active_profile_id
            || before.profiles != next.profiles
            || before.macros != next.macros
            || before.per_app_rules != next.per_app_rules
            || before.ignore_injected_events != next.ignore_injected_events;
        if refresh {
            data.dpi_shift = false;
        }
        data.config = next;
        data.preview_id = data.preview_id.wrapping_add(1);
        let result = self
            .apply_dpi(&data)
            .map_err(|err| format!("Configuration saved but DPI could not be applied: {err}"));
        if refresh {
            if let Some(engine) = app.try_state::<EngineHandle>() {
                engine.update_config(data.config.clone());
            }
        }
        result
    }
    pub(crate) fn set_startup(&self, app: &AppHandle, enabled: bool) -> Result<(), String> {
        let previous = startup::is_enabled().unwrap_or(!enabled);
        startup::set_enabled(enabled).map_err(|err| err.to_string())?;
        let mut data = self.data.lock().unwrap();
        let mut next = data.config.clone();
        next.startup_enabled = enabled;
        if let Err(error) = storage::save_config(&next) {
            let _ = startup::set_enabled(previous);
            return Err(error);
        }
        data.config = next;
        data.preview_id = data.preview_id.wrapping_add(1);
        let _ = app.emit("anybind://config-changed", data.config.clone());
        Ok(())
    }
    pub(crate) fn set_effective_enabled(&self, enabled: bool) {
        let mut data = self.data.lock().unwrap();
        data.effective_enabled = enabled;
        data.dpi_shift = false;
        data.preview_id = data.preview_id.wrapping_add(1);
        if let Err(error) = self.apply_dpi(&data) {
            eprintln!("AnyBind pointer speed: {error}");
        }
    }
    pub(crate) fn panic_disable(&self, app: &AppHandle) {
        let mut data = self.data.lock().unwrap_or_else(|error| error.into_inner());
        data.config.global_enabled = false;
        data.effective_enabled = false;
        data.dpi_shift = false;
        data.preview_id = data.preview_id.wrapping_add(1);
        if let Err(error) = self.dpi.restore() {
            eprintln!("AnyBind panic DPI restore: {error}");
        }
        if let Err(error) = storage::save_config(&data.config) {
            eprintln!("AnyBind panic disable save: {error}");
        }
        let config = data.config.clone();
        if let Some(engine) = app.try_state::<EngineHandle>() {
            engine.update_config(config.clone());
        }
        drop(data);
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || tray::sync_enabled(&handle));
        let _ = app.emit("anybind://config-changed", config);
    }
    pub(crate) fn set_dpi_shift(&self, active: bool) {
        let mut data = self.data.lock().unwrap();
        data.dpi_shift = active;
        data.preview_id = data.preview_id.wrapping_add(1);
        if let Err(error) = self.apply_dpi(&data) {
            eprintln!("AnyBind pointer speed: {error}");
        }
    }
    pub(crate) fn execute_action(
        &self,
        app: &AppHandle,
        action: OutputAction,
    ) -> Result<(), String> {
        let allow_app_launch = {
            let data = self.data.lock().unwrap();
            if EXITING.load(Ordering::Acquire) || !data.config.global_enabled {
                return Ok(());
            }
            data.config.allow_app_launch
        };
        match action {
            OutputAction::MouseAction {
                action:
                    action @ (MouseOutput::DpiStageUp
                    | MouseOutput::DpiStageDown
                    | MouseOutput::DpiCycleUp
                    | MouseOutput::DpiCycleDown),
            } => self.update_config(app, |cfg| {
                dpi::change_stage(&mut cfg.dpi, action);
                Ok(())
            }),
            OutputAction::ProfileSwitch {
                profile_id,
                cycle_next,
            } => self.update_config(app, |cfg| {
                if cycle_next {
                    let current = cfg
                        .profiles
                        .iter()
                        .position(|profile| profile.id == cfg.active_profile_id)
                        .unwrap_or(0);
                    cfg.active_profile_id =
                        cfg.profiles[(current + 1) % cfg.profiles.len()].id.clone();
                } else if let Some(id) = profile_id {
                    cfg.active_profile_id = id;
                }
                Ok(())
            }),
            action => actions::execute(action, allow_app_launch).map_err(|err| err.to_string()),
        }
    }
    pub(crate) fn preview_dpi(&self, app: AppHandle, index: usize) -> Result<(), String> {
        let mut data = self.data.lock().unwrap();
        if !data.config.global_enabled {
            return Err("Enable AnyBind before testing a DPI stage".into());
        }
        let speed = *data
            .config
            .dpi
            .stages
            .get(index)
            .ok_or("DPI stage index is out of bounds")?;
        self.dpi.apply(speed).map_err(|err| err.to_string())?;
        data.preview_id = data.preview_id.wrapping_add(1);
        let id = data.preview_id;
        tauri::async_runtime::spawn_blocking(move || {
            std::thread::sleep(Duration::from_millis(750));
            let state = app.state::<AppState>();
            let data = state.data.lock().unwrap();
            if data.preview_id == id {
                let _ = state.apply_dpi(&data);
            }
        });
        Ok(())
    }
}

fn validate_bindings(config: &AppConfig) -> Result<(), String> {
    if config
        .profiles
        .iter()
        .flat_map(|profile| &profile.bindings)
        .any(|rule| rule.enabled && rule.blocks_left_click())
    {
        return Err("An enabled standalone left click cannot be disabled".into());
    }
    Ok(())
}

pub fn run() {
    if let Err(error) = system::admin::wait_for_previous_instance() {
        eprintln!("AnyBind relaunch: {error}");
        return;
    }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if !args.iter().any(|arg| arg == "--minimized") {
                let _ = tray::open_settings(app);
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let mut config = storage::load_config();
            if let Ok(actual) = startup::sync_on_startup() {
                if config.startup_enabled != actual {
                    config.startup_enabled = actual;
                    let _ = storage::save_config(&config);
                }
            }
            app.manage(AppState::new(config.clone())?);
            tray::setup(app.handle())?;
            if !std::env::args_os().any(|arg| arg == "--minimized") {
                tray::open_settings(app.handle())?;
            }
            app.manage(
                EngineHandle::start(app.handle().clone(), config).map_err(io::Error::other)?,
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_config,
            commands::get_catalog,
            commands::set_global_enabled,
            commands::set_active_profile,
            commands::start_capture,
            commands::stop_capture,
            commands::list_running_apps,
            commands::export_config_groups,
            commands::import_config_groups,
            commands::preview_import_file,
            commands::import_config_file,
            commands::export_config_file,
            commands::minimize_or_close,
            commands::set_startup_enabled,
            commands::get_system_status,
            commands::relaunch_as_admin,
            commands::test_dpi_stage,
            commands::is_portable_mode,
            commands::prepare_for_update,
            commands::open_release_page
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if let Some(engine) = window.try_state::<EngineHandle>() {
                    engine.stop_capture();
                }
                let _ = window.destroy();
            }
        })
        .build(tauri::generate_context!())
        .expect("Unable to initialize AnyBind");
    app.run(|app, event| match event {
        RunEvent::ExitRequested { api, .. } if !EXITING.load(Ordering::Acquire) => {
            api.prevent_exit()
        }
        RunEvent::Exit => {
            EXITING.store(true, Ordering::Release);
            app.state::<EngineHandle>().shutdown();
            let _ = app.state::<AppState>().dpi.restore();
        }
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use config::model::{BindingGroup, BindingRule, InputTrigger, MouseButtonId};

    #[test]
    fn enabled_standalone_left_disable_is_rejected() {
        let mut cfg = AppConfig::default();
        let left = InputTrigger::MouseButton {
            button: MouseButtonId::Left,
        };
        cfg.profiles[0].bindings.push(BindingRule {
            id: "c846345a-061f-4b83-9325-8eef71b48ebf".into(),
            name: "Disable left".into(),
            enabled: true,
            group: BindingGroup::Mouse,
            trigger: left.clone(),
            action: OutputAction::Disable,
            chord_options: None,
        });
        assert!(validate_bindings(&cfg).is_err());
        cfg.profiles[0].bindings[0].enabled = false;
        assert!(validate_bindings(&cfg).is_ok());
        let rule = &mut cfg.profiles[0].bindings[0];
        rule.enabled = true;
        rule.trigger = InputTrigger::Combo {
            hold: Box::new(InputTrigger::MouseButton {
                button: MouseButtonId::Right,
            }),
            extra_holds: vec![],
            press: Box::new(left),
        };
        assert!(validate_bindings(&cfg).is_ok());
    }
}
