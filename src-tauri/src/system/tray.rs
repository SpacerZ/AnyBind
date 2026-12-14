use crate::{AppState, EXITING};
use std::sync::atomic::Ordering;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, Wry,
};

pub fn open_settings(app: &AppHandle) -> tauri::Result<()> {
    let window = match app.get_webview_window("main") {
        Some(window) => window,
        None => WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
            .title("AnyBind")
            .decorations(false)
            .inner_size(1100.0, 700.0)
            .min_inner_size(960.0, 620.0)
            .center()
            .build()?,
    };
    window.show()?;
    window.unminimize()?;
    window.set_focus()
}

struct TrayMenu {
    open: MenuItem<Wry>,
    toggle: MenuItem<Wry>,
    exit: MenuItem<Wry>,
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let items = TrayMenu {
        open: MenuItem::with_id(app, "settings", "Open Settings", true, None::<&str>)?,
        toggle: MenuItem::with_id(app, "enabled", "Pause", true, None::<&str>)?,
        exit: MenuItem::with_id(app, "quit", "Exit", true, None::<&str>)?,
    };
    let menu = Menu::with_items(app, &[&items.open, &items.toggle, &items.exit])?;
    app.manage(items);
    sync_enabled(app);
    let mut builder = TrayIconBuilder::with_id("anybind")
        .tooltip("AnyBind")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "enabled" => {
                let state = app.state::<AppState>();
                if let Err(error) = state.update_config(app, |cfg| {
                    cfg.global_enabled = !cfg.global_enabled;
                    Ok(())
                }) {
                    eprintln!("AnyBind global enable: {error}");
                }
                sync_enabled(app);
            }
            "settings" => {
                let _ = open_settings(app);
            }
            "quit" => {
                EXITING.store(true, Ordering::Release);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                let _ = open_settings(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
pub fn sync_enabled(app: &AppHandle) {
    if let Some(items) = app.try_state::<TrayMenu>() {
        let cfg = app.state::<AppState>().config();
        let (open, toggle, exit) = match (cfg.language.as_str(), cfg.global_enabled) {
            ("vi", true) => ("Mở cài đặt", "Tạm dừng", "Thoát"),
            ("vi", false) => ("Mở cài đặt", "Bật lại", "Thoát"),
            (_, true) => ("Open Settings", "Pause", "Exit"),
            (_, false) => ("Open Settings", "Resume", "Exit"),
        };
        let _ = items.open.set_text(open);
        let _ = items.toggle.set_text(toggle);
        let _ = items.exit.set_text(exit);
    }
}
