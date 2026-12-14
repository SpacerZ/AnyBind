use crate::engine::actions::shell;
use std::{mem::size_of, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{CloseHandle, WAIT_TIMEOUT},
    Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY},
    System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, WaitForSingleObject, PROCESS_SYNCHRONIZE,
    },
};

pub fn is_elevated() -> bool {
    let mut token = null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return false;
    }
    let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut returned = 0;
    let result = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            (&mut elevation as *mut TOKEN_ELEVATION).cast(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        )
    };
    unsafe { CloseHandle(token) };
    result != 0 && elevation.TokenIsElevated != 0
}
pub fn relaunch_as_admin() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    shell(
        "runas",
        exe,
        format!("--restart-parent {}", std::process::id()),
    )
    .map_err(|err| err.to_string())
}

pub fn wait_for_previous_instance() -> Result<(), String> {
    let mut args = std::env::args_os();
    let Some(pid) = args
        .find(|arg| arg == "--restart-parent")
        .and_then(|_| args.next())
        .and_then(|arg| arg.to_str()?.parse::<u32>().ok())
    else {
        return Ok(());
    };
    let parent = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    if parent.is_null() {
        return Ok(());
    }
    // Let the old process release Tauri's single-instance mutex before creating the new app.
    let status = unsafe { WaitForSingleObject(parent, 10_000) };
    unsafe { CloseHandle(parent) };
    if status == WAIT_TIMEOUT {
        return Err("The previous AnyBind instance did not exit".into());
    }
    Ok(())
}
