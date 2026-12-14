use crate::config::model::*;
use std::{
    ffi::OsStr,
    io,
    mem::size_of,
    os::windows::ffi::OsStrExt,
    ptr::{null, null_mut},
};
use windows_sys::Win32::System::Shutdown::LockWorkStation;
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::*, Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL,
};
pub const ANYBIND_EXTRA_INFO: usize = 0x414E5942;

pub fn wide(value: impl AsRef<OsStr>) -> Vec<u16> {
    value.as_ref().encode_wide().chain(Some(0)).collect()
}

fn send(inputs: &[INPUT]) {
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            size_of::<INPUT>() as i32,
        )
    };
}
fn key_input(vk: u16, scan: u16, extended: bool, down: bool) -> INPUT {
    let mut flags = if down { 0 } else { KEYEVENTF_KEYUP };
    if scan != 0 {
        flags |= KEYEVENTF_SCANCODE;
    }
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: if scan == 0 { vk } else { 0 },
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: ANYBIND_EXTRA_INFO,
            },
        },
    }
}
fn mouse_input(flags: u32, data: u32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: ANYBIND_EXTRA_INFO,
            },
        },
    }
}
fn button_input(button: MouseButtonId, down: bool) -> INPUT {
    use MouseButtonId::*;
    let (press, release, data) = match button {
        Left => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, 0),
        Right => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, 0),
        Middle => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, 0),
        X1 => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 1),
        X2 => (MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, 2),
    };
    mouse_input(if down { press } else { release }, data)
}
pub fn key(vk: u16, scan: u16, extended: bool, down: bool) {
    send(&[key_input(vk, scan, extended, down)]);
}
pub fn button(button: MouseButtonId, down: bool) {
    send(&[button_input(button, down)]);
}
fn click(button: MouseButtonId, times: usize) {
    send(&[button_input(button, true), button_input(button, false)].repeat(times));
}
fn scroll(dir: ScrollDir) {
    let flags = if matches!(dir, ScrollDir::Left | ScrollDir::Right) {
        MOUSEEVENTF_HWHEEL
    } else {
        MOUSEEVENTF_WHEEL
    };
    let delta = if matches!(dir, ScrollDir::Down | ScrollDir::Left) {
        -120i32
    } else {
        120
    };
    send(&[mouse_input(flags, delta as u32)]);
}
pub fn replay(trigger: &InputTrigger, down: bool) {
    match trigger {
        InputTrigger::Key {
            vk, scan, extended, ..
        } => key(*vk, *scan, *extended, down),
        InputTrigger::MouseButton { button: id } => button(*id, down),
        InputTrigger::MouseScroll { dir } if down => scroll(*dir),
        _ => {}
    }
}
pub fn replay_tap(trigger: &InputTrigger) {
    match *trigger {
        InputTrigger::Key {
            vk, scan, extended, ..
        } => send(&[
            key_input(vk, scan, extended, true),
            key_input(vk, scan, extended, false),
        ]),
        InputTrigger::MouseButton { button } => click(button, 1),
        _ => {}
    }
}

fn shortcut(modifiers: &[u16], vk: u16) {
    let event = |vk, down| {
        key_input(
            vk,
            0,
            matches!(vk,0x21..=0x28|0x2c..=0x2e|0x5b..=0x5d|0x5f|0x6f|0x90|0xa3|0xa5..=0xb7),
            down,
        )
    };
    let mut inputs: Vec<_> = modifiers
        .iter()
        .map(|&modifier| event(modifier, true))
        .collect();
    inputs.extend([event(vk, true), event(vk, false)]);
    inputs.extend(
        modifiers
            .iter()
            .rev()
            .map(|&modifier| event(modifier, false)),
    );
    send(&inputs);
}
pub fn shell(verb: &str, path: impl AsRef<OsStr>, args: impl AsRef<OsStr>) -> io::Result<()> {
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            wide(verb).as_ptr(),
            wide(path).as_ptr(),
            wide(args).as_ptr(),
            null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    if result <= 32 {
        return Err(io::Error::other(format!("ShellExecuteW failed ({result})")));
    }
    Ok(())
}
pub fn execute(action: OutputAction, allow_app_launch: bool) -> io::Result<()> {
    if !allow_app_launch && action.requires_app_launch_permission() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "App launch is disabled",
        ));
    }
    use MouseButtonId::*;
    use SystemOutputAction::*;
    match action {
        OutputAction::MouseAction { action } => match action {
            MouseOutput::LeftClick => click(Left, 1),
            MouseOutput::RightClick => click(Right, 1),
            MouseOutput::MiddleClick => click(Middle, 1),
            MouseOutput::DoubleClick => click(Left, 2),
            MouseOutput::Backward => click(X1, 1),
            MouseOutput::Forward => click(X2, 1),
            MouseOutput::ScrollUp => scroll(ScrollDir::Up),
            MouseOutput::ScrollDown => scroll(ScrollDir::Down),
            MouseOutput::ScrollLeft => scroll(ScrollDir::Left),
            MouseOutput::ScrollRight => scroll(ScrollDir::Right),
            _ => {}
        },
        OutputAction::KeyboardKey {
            vk, scan, extended, ..
        } => send(&[
            key_input(vk, scan, extended, true),
            key_input(vk, scan, extended, false),
        ]),
        OutputAction::ShortcutKeys { modifiers, key, .. } => shortcut(&modifiers, key),
        OutputAction::Multimedia { action } => shortcut(
            &[],
            match action {
                MediaAction::PlayPause => 0xb3,
                MediaAction::Stop => 0xb2,
                MediaAction::NextTrack => 0xb0,
                MediaAction::PrevTrack => 0xb1,
                MediaAction::VolumeUp => 0xaf,
                MediaAction::VolumeDown => 0xae,
                MediaAction::Mute => 0xad,
            },
        ),
        OutputAction::WebBrowser { action } => shortcut(
            &[],
            match action {
                BrowserAction::Back => 0xa6,
                BrowserAction::Forward => 0xa7,
                BrowserAction::Refresh => 0xa8,
                BrowserAction::Stop => 0xa9,
                BrowserAction::Search => 0xaa,
                BrowserAction::Favorites => 0xab,
                BrowserAction::Home => 0xac,
            },
        ),
        OutputAction::WebLink { url } => return shell("open", url, ""),
        OutputAction::Email { address } => return shell("open", format!("mailto:{address}"), ""),
        OutputAction::Calculator => return shell("open", "calc.exe", ""),
        OutputAction::MyComputer => return shell("open", "explorer.exe", "shell:MyComputerFolder"),
        OutputAction::LaunchApp { path, args } => return shell("open", path, args),
        OutputAction::SystemAction { action } => match action {
            LockScreen => {
                if unsafe { LockWorkStation() } == 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            Sleep => shortcut(&[], 0x5f),
            TaskManager => shortcut(&[0xa2, 0xa0], 0x1b),
            ShowDesktop => shortcut(&[0x5b], 0x44),
            ScreenshotSnip => shortcut(&[0x5b, 0xa0], 0x53),
            SwitchWindow => shortcut(&[0xa4], 9),
            TaskView => shortcut(&[0x5b], 9),
            VirtualDesktopLeft => shortcut(&[0x5b, 0xa2], 0x25),
            VirtualDesktopRight => shortcut(&[0x5b, 0xa2], 0x27),
        },
        OutputAction::Disable | OutputAction::Macro { .. } | OutputAction::ProfileSwitch { .. } => {
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_launch_actions_require_permission() {
        for action in [
            OutputAction::LaunchApp {
                path: "test.exe".into(),
                args: String::new(),
            },
            OutputAction::WebLink {
                url: "https://example.com".into(),
            },
            OutputAction::Email {
                address: "user@example.com".into(),
            },
        ] {
            assert_eq!(
                execute(action, false).unwrap_err().kind(),
                io::ErrorKind::PermissionDenied
            );
        }
    }
}
