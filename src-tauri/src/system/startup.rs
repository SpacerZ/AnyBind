use crate::engine::actions::wide;
use std::{
    ffi::OsString,
    io,
    mem::size_of,
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::*,
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const VALUE: &str = "AnyBind";

struct RunKey(HKEY);
impl RunKey {
    fn open(subkey: &str, access: REG_SAM_FLAGS) -> io::Result<Self> {
        let mut key = null_mut();
        let result = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                wide(subkey).as_ptr(),
                0,
                access,
                &mut key,
            )
        };
        if result != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(result as i32));
        }
        Ok(Self(key))
    }
}
impl Drop for RunKey {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

fn normalize_path(path: &str) -> String {
    let path = path.trim().replace('/', "\\").to_lowercase();
    path.strip_prefix("\\\\?\\").unwrap_or(&path).to_owned()
}

pub(crate) fn build_command(exe: &Path) -> String {
    format!("\"{}\" --minimized", exe.display())
}

pub(crate) fn extract_exe_path(command: &str) -> &str {
    let trimmed = command.trim();
    if let Some(rest) = trimmed.strip_prefix('"') {
        return rest.split('"').next().unwrap_or("").trim();
    }
    if let Some(idx) = trimmed.to_ascii_lowercase().find(".exe") {
        return trimmed[..idx + 4].trim();
    }
    trimmed.split_whitespace().next().unwrap_or("")
}

pub(crate) fn same_exe_path(command: &str, current_exe: &Path) -> bool {
    let extracted = extract_exe_path(command);
    !extracted.is_empty() && normalize_path(extracted) == normalize_path(&current_exe.to_string_lossy())
}

pub(crate) fn is_startup_approved_enabled(bytes: &[u8]) -> bool {
    bytes.first().is_none_or(|b| (b & 1) == 0)
}

fn read_run_value() -> io::Result<Option<String>> {
    let key = match RunKey::open(RUN_KEY, KEY_QUERY_VALUE) {
        Ok(key) => key,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let name = wide(VALUE);
    let mut reg_type = 0u32;
    let mut size = 0u32;
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            name.as_ptr(),
            null(),
            &mut reg_type,
            null_mut(),
            &mut size,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    if size == 0 {
        return Ok(Some(String::new()));
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2)];
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            name.as_ptr(),
            null(),
            &mut reg_type,
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Ok(Some(String::from_utf16_lossy(&buf[..len])))
}

fn is_approved_in_task_manager() -> io::Result<bool> {
    let key = match RunKey::open(APPROVED_KEY, KEY_QUERY_VALUE) {
        Ok(key) => key,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(error),
    };
    let name = wide(VALUE);
    let mut reg_type = 0u32;
    let mut size = 0u32;
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            name.as_ptr(),
            null(),
            &mut reg_type,
            null_mut(),
            &mut size,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(true);
    }
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    let mut buf = vec![0u8; size as usize];
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            name.as_ptr(),
            null(),
            &mut reg_type,
            buf.as_mut_ptr(),
            &mut size,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(io::Error::from_raw_os_error(status as i32));
    }
    Ok(is_startup_approved_enabled(&buf[..size as usize]))
}

fn clear_approved_override() -> io::Result<()> {
    let key = match RunKey::open(APPROVED_KEY, KEY_SET_VALUE) {
        Ok(key) => key,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let result = unsafe { RegDeleteValueW(key.0, wide(VALUE).as_ptr()) };
    if result == ERROR_SUCCESS || result == ERROR_FILE_NOT_FOUND {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(result as i32))
    }
}

pub fn is_enabled() -> io::Result<bool> {
    let Some(command) = read_run_value()? else {
        return Ok(false);
    };
    let current_exe = std::env::current_exe()?;
    if !same_exe_path(&command, &current_exe) {
        return Ok(false);
    }
    is_approved_in_task_manager()
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    let mut key = null_mut();
    if enabled {
        let result = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                wide(RUN_KEY).as_ptr(),
                0,
                null(),
                0,
                KEY_SET_VALUE,
                null(),
                &mut key,
                null_mut(),
            )
        };
        if result != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(result as i32));
        }
    }
    let key = if enabled {
        RunKey(key)
    } else {
        match RunKey::open(RUN_KEY, KEY_SET_VALUE) {
            Ok(key) => key,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                clear_approved_override()?;
                return Ok(());
            }
            Err(error) => return Err(error),
        }
    };
    let name = wide(VALUE);
    let result = if enabled {
        let command = OsString::from(build_command(&std::env::current_exe()?));
        let command = wide(command);
        unsafe {
            RegSetValueExW(
                key.0,
                name.as_ptr(),
                0,
                REG_SZ,
                command.as_ptr().cast(),
                (command.len() * size_of::<u16>()) as u32,
            )
        }
    } else {
        unsafe { RegDeleteValueW(key.0, name.as_ptr()) }
    };
    if result == ERROR_SUCCESS || (!enabled && result == ERROR_FILE_NOT_FOUND) {
        clear_approved_override()?;
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(result as i32))
    }
}

pub fn sync_on_startup() -> io::Result<bool> {
    if let Some(command) = read_run_value()? {
        let current_exe = std::env::current_exe()?;
        if !same_exe_path(&command, &current_exe) && is_approved_in_task_manager()? {
            let old_exe = extract_exe_path(&command);
            if !old_exe.is_empty() && !Path::new(old_exe).exists() {
                set_enabled(true)?;
            }
        }
    }
    is_enabled()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_and_exe_path_matching_handles_quotes_and_case() {
        let exe = Path::new(r"C:\Users\Admin\AppData\Local\AnyBind\anybind.exe");
        let cmd = build_command(exe);
        assert_eq!(cmd, "\"C:\\Users\\Admin\\AppData\\Local\\AnyBind\\anybind.exe\" --minimized");
        assert_eq!(extract_exe_path(&cmd), r"C:\Users\Admin\AppData\Local\AnyBind\anybind.exe");
        assert!(same_exe_path(&cmd.to_uppercase(), exe));
        assert!(same_exe_path(r"\\?\C:/Users/admin/AppData/Local/AnyBind/anybind.exe --minimized", exe));
        assert!(!same_exe_path(r#""D:\Other\anybind.exe" --minimized"#, exe));
    }

    #[test]
    fn startup_approved_binary_flags_match_windows_convention() {
        assert!(is_startup_approved_enabled(&[]));
        assert!(is_startup_approved_enabled(&[0x02, 0, 0, 0]));
        assert!(is_startup_approved_enabled(&[0x06, 0, 0, 0]));
        assert!(!is_startup_approved_enabled(&[0x03, 0, 0, 0]));
        assert!(!is_startup_approved_enabled(&[0x07, 0, 0, 0]));
    }
}
