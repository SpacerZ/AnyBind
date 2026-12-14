use crate::config::model::{DpiConfig, MouseOutput};
use std::{ffi::c_void, io, sync::Mutex};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETMOUSESPEED, SPI_SETMOUSESPEED,
};

pub struct DpiManager {
    original_speed: u32,
    applied: Mutex<Option<u32>>,
}
impl DpiManager {
    pub fn new() -> io::Result<Self> {
        let mut original_speed = 0u32;
        let result = unsafe {
            SystemParametersInfoW(
                SPI_GETMOUSESPEED,
                0,
                (&mut original_speed as *mut u32).cast(),
                0,
            )
        };
        if result == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            original_speed,
            applied: Mutex::new(None),
        })
    }
    pub fn apply(&self, speed: u8) -> io::Result<()> {
        let mut applied = self.applied.lock().unwrap();
        let speed = u32::from(speed.clamp(1, 20));
        if *applied != Some(speed) {
            Self::set(speed)?;
            *applied = Some(speed);
        }
        Ok(())
    }
    pub fn apply_stage(&self, config: &DpiConfig) -> io::Result<()> {
        config
            .stages
            .get(config.current_stage_index)
            .map_or_else(|| self.restore(), |speed| self.apply(*speed))
    }
    pub fn restore(&self) -> io::Result<()> {
        let mut applied = self.applied.lock().unwrap();
        if applied.is_some() {
            Self::set(self.original_speed)?;
            *applied = None;
        }
        Ok(())
    }
    fn set(speed: u32) -> io::Result<()> {
        let result = unsafe {
            SystemParametersInfoW(SPI_SETMOUSESPEED, 0, speed as usize as *mut c_void, 0)
        };
        if result == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}
impl Drop for DpiManager {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

pub fn change_stage(config: &mut DpiConfig, action: MouseOutput) {
    use MouseOutput::*;
    let Some(last) = config.stages.len().checked_sub(1) else {
        return;
    };
    let current = config.current_stage_index.min(last);
    config.current_stage_index = match action {
        DpiStageUp => (current + 1).min(last),
        DpiStageDown => current.saturating_sub(1),
        DpiCycleUp => (current + 1) % config.stages.len(),
        DpiCycleDown => current.checked_sub(1).unwrap_or(last),
        _ => current,
    };
}
