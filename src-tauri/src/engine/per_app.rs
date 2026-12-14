use crate::config::model::{AppConfig, PerAppMode};
use serde::Serialize;
use std::{collections::BTreeMap, path::Path, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, LPARAM},
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::{
        Accessibility::{SetWinEventHook, HWINEVENTHOOK, WINEVENTPROC},
        WindowsAndMessaging::*,
    },
};

#[derive(Debug, PartialEq, Eq)]
pub enum EffectiveEngineMode {
    Disabled,
    ActiveProfile(String),
}

fn normalize(path: &str) -> String {
    let path = path.replace('/', "\\").to_lowercase();
    path.strip_prefix("\\\\?\\").unwrap_or(&path).to_owned()
}
pub fn resolve_effective_state(cfg: &AppConfig, exe_path: Option<&str>) -> EffectiveEngineMode {
    use EffectiveEngineMode::*;
    if !cfg.global_enabled {
        return Disabled;
    }
    if let Some(path) = exe_path.map(normalize) {
        if let Some(rule) = cfg
            .per_app_rules
            .iter()
            .find(|rule| rule.enabled && normalize(&rule.exe_path) == path)
        {
            match &rule.mode {
                PerAppMode::DisableApp => return Disabled,
                PerAppMode::UseProfile { profile_id }
                    if cfg.profiles.iter().any(|p| &p.id == profile_id) =>
                {
                    return ActiveProfile(profile_id.clone())
                }
                _ => {}
            }
        }
    }
    ActiveProfile(cfg.active_profile_id.clone())
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningAppInfo {
    pub app_name: String,
    pub exe_path: String,
}
pub fn install_listener(callback: WINEVENTPROC) -> HWINEVENTHOOK {
    unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            null_mut(),
            callback,
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    }
}
pub fn foreground_pid() -> Option<u32> {
    window_pid(unsafe { GetForegroundWindow() })
}

pub fn window_pid(window: HWND) -> Option<u32> {
    let mut pid = 0;
    if !window.is_null() {
        unsafe { GetWindowThreadProcessId(window, &mut pid) };
    }
    (pid != 0).then_some(pid)
}
pub fn window_path(window: HWND) -> Option<String> {
    let pid = window_pid(window)?;
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return None;
    }
    let mut buffer = vec![0u16; 32768];
    let mut len = buffer.len() as u32;
    let result = unsafe { QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut len) };
    unsafe { CloseHandle(process) };
    (result != 0).then(|| String::from_utf16_lossy(&buffer[..len as usize]))
}
pub fn list_running_apps() -> Vec<RunningAppInfo> {
    unsafe extern "system" fn visit(window: HWND, data: LPARAM) -> i32 {
        if unsafe { IsWindowVisible(window) } != 0 && window_pid(window) != Some(std::process::id())
        {
            if let Some(exe_path) = window_path(window) {
                let apps = unsafe { &mut *(data as *mut BTreeMap<String, RunningAppInfo>) };
                let app_name = Path::new(&exe_path)
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                apps.entry(normalize(&exe_path))
                    .or_insert(RunningAppInfo { app_name, exe_path });
            }
        }
        1
    }
    let mut apps = BTreeMap::<String, RunningAppInfo>::new();
    unsafe { EnumWindows(Some(visit), (&mut apps as *mut BTreeMap<_, _>) as LPARAM) };
    apps.into_values().collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::model::{PerAppRule, Profile};
    fn config(mode: PerAppMode) -> AppConfig {
        let mut cfg = AppConfig::default();
        cfg.profiles.push(Profile {
            id: "work".into(),
            name: "Work".into(),
            bindings: vec![],
        });
        cfg.per_app_rules.push(PerAppRule {
            id: "editor".into(),
            app_name: "Editor".into(),
            exe_path: "C:/Apps/Editor.exe".into(),
            enabled: true,
            mode,
        });
        cfg
    }
    const EDITOR: Option<&str> = Some("c:/apps/EDITOR.EXE");
    #[test]
    fn global_disable_wins() {
        let mut cfg = config(PerAppMode::UseProfile {
            profile_id: "work".into(),
        });
        cfg.global_enabled = false;
        assert_eq!(
            resolve_effective_state(&cfg, EDITOR),
            EffectiveEngineMode::Disabled
        );
    }
    #[test]
    fn app_disable_wins() {
        assert_eq!(
            resolve_effective_state(&config(PerAppMode::DisableApp), EDITOR),
            EffectiveEngineMode::Disabled
        );
    }
    #[test]
    fn app_profile_is_used() {
        let cfg = config(PerAppMode::UseProfile {
            profile_id: "work".into(),
        });
        assert_eq!(
            resolve_effective_state(&cfg, EDITOR),
            EffectiveEngineMode::ActiveProfile("work".into())
        );
    }
    #[test]
    fn fallback_uses_active_profile() {
        let cfg = config(PerAppMode::UseProfile {
            profile_id: "missing".into(),
        });
        for path in [None, EDITOR, Some("C:/Other/Editor.exe")] {
            assert_eq!(
                resolve_effective_state(&cfg, path),
                EffectiveEngineMode::ActiveProfile("default".into())
            );
        }
    }
}
