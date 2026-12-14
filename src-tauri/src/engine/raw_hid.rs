use super::actions::wide;
use crate::config::model::InputTrigger;
use std::{
    collections::{BTreeSet, HashMap},
    io,
    mem::{offset_of, size_of, zeroed},
    ptr::{null, null_mut, read_unaligned},
};
use windows_sys::Win32::{
    Devices::HumanInterfaceDevice::{
        HidP_GetUsagesEx, HidP_Input, HidP_MaxUsageListLength, USAGE_AND_PAGE,
    },
    Foundation::{HANDLE, HWND},
    System::LibraryLoader::GetModuleHandleW,
    UI::{Input::*, WindowsAndMessaging::*},
};

pub fn create_window(proc: WNDPROC) -> io::Result<HWND> {
    let name = wide("AnyBindRawInput");
    let instance = unsafe { GetModuleHandleW(null()) };
    let class = WNDCLASSW {
        lpfnWndProc: proc,
        hInstance: instance,
        lpszClassName: name.as_ptr(),
        ..unsafe { zeroed() }
    };
    if unsafe { RegisterClassW(&class) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let window = unsafe {
        CreateWindowExW(
            0,
            name.as_ptr(),
            name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            // A hidden top-level window also receives session change notifications.
            null_mut(),
            null_mut(),
            instance,
            null(),
        )
    };
    if window.is_null() {
        let error = io::Error::last_os_error();
        unsafe { UnregisterClassW(name.as_ptr(), instance) };
        return Err(error);
    }
    let devices =
        [(1, 2, 0), (0x0c, 1, 0), (0xff00, 0, RIDEV_PAGEONLY)].map(|(page, usage, flags)| {
            RAWINPUTDEVICE {
                usUsagePage: page,
                usUsage: usage,
                dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY | flags,
                hwndTarget: window,
            }
        });
    if unsafe {
        RegisterRawInputDevices(
            devices.as_ptr(),
            devices.len() as u32,
            size_of::<RAWINPUTDEVICE>() as u32,
        )
    } == 0
    {
        let error = io::Error::last_os_error();
        destroy_window(window);
        return Err(error);
    }
    Ok(window)
}
pub fn destroy_window(window: HWND) {
    unsafe {
        DestroyWindow(window);
        UnregisterClassW(wide("AnyBindRawInput").as_ptr(), GetModuleHandleW(null()));
    }
}
struct Device {
    vendor: u16,
    product: u16,
    preparsed: Vec<usize>,
    usages: Vec<USAGE_AND_PAGE>,
    reports: HashMap<u8, BTreeSet<(u16, u16)>>,
}
impl Device {
    fn load(handle: HANDLE) -> Option<Self> {
        let mut info: RID_DEVICE_INFO = unsafe { zeroed() };
        let mut size = size_of::<RID_DEVICE_INFO>() as u32;
        info.cbSize = size;
        let result = unsafe {
            GetRawInputDeviceInfoW(
                handle,
                RIDI_DEVICEINFO,
                (&mut info as *mut RID_DEVICE_INFO).cast(),
                &mut size,
            )
        };
        if result == u32::MAX || info.dwType != RIM_TYPEHID {
            return None;
        }
        let hid = unsafe { info.Anonymous.hid };
        let mut size = 0;
        let result =
            unsafe { GetRawInputDeviceInfoW(handle, RIDI_PREPARSEDDATA, null_mut(), &mut size) };
        if result != 0 || size == 0 || size > 1024 * 1024 {
            return None;
        }
        let mut preparsed = vec![0usize; (size as usize).div_ceil(size_of::<usize>())];
        if unsafe {
            GetRawInputDeviceInfoW(
                handle,
                RIDI_PREPARSEDDATA,
                preparsed.as_mut_ptr().cast(),
                &mut size,
            )
        } == u32::MAX
        {
            return None;
        }
        let count = unsafe { HidP_MaxUsageListLength(HidP_Input, 0, preparsed.as_ptr() as isize) };
        if count == 0 || count > u16::MAX as u32 {
            return None;
        }
        Some(Self {
            vendor: hid.dwVendorId as u16,
            product: hid.dwProductId as u16,
            preparsed,
            usages: vec![
                USAGE_AND_PAGE {
                    Usage: 0,
                    UsagePage: 0
                };
                count as usize
            ],
            reports: HashMap::new(),
        })
    }
    fn trigger(&self, (usage_page, usage): (u16, u16)) -> InputTrigger {
        InputTrigger::RawHid {
            usage_page,
            usage,
            vendor_id: self.vendor,
            product_id: self.product,
            button_index: usage,
            label: format!("HID {usage_page:04X}:{usage:04X}"),
        }
    }
    fn apply(&mut self, report: &[u8], events: &mut Vec<(InputTrigger, bool)>) {
        let mut count = self.usages.len() as u32;
        let status = unsafe {
            HidP_GetUsagesEx(
                HidP_Input,
                0,
                self.usages.as_mut_ptr(),
                &mut count,
                self.preparsed.as_ptr() as isize,
                report.as_ptr(),
                report.len() as u32,
            )
        };
        if status != 0x0011_0000 {
            return;
        }
        let current: BTreeSet<_> = self
            .usages
            .iter()
            .take(count as usize)
            .map(|item| (item.UsagePage, item.Usage))
            .collect();
        let old = self.reports.remove(&report[0]).unwrap_or_default();
        let other = |usage| self.reports.values().any(|set| set.contains(usage));
        events.extend(
            old.difference(&current)
                .filter(|usage| !other(usage))
                .map(|usage| (self.trigger(*usage), false)),
        );
        events.extend(
            current
                .difference(&old)
                .filter(|usage| !other(usage))
                .map(|usage| (self.trigger(*usage), true)),
        );
        self.reports.insert(report[0], current);
    }
}
#[derive(Default)]
pub struct RawHid {
    devices: HashMap<usize, Option<Device>>,
}
impl RawHid {
    pub fn remove(&mut self, device: usize) -> Vec<(InputTrigger, bool)> {
        let Some(Some(device)) = self.devices.remove(&device) else {
            return vec![];
        };
        let active: BTreeSet<_> = device.reports.values().flatten().copied().collect();
        active
            .into_iter()
            .map(|usage| (device.trigger(usage), false))
            .collect()
    }
    pub fn read(&mut self, input: HRAWINPUT) -> Vec<(InputTrigger, bool)> {
        let header_size = size_of::<RAWINPUTHEADER>() as u32;
        let mut size = 0;
        let result =
            unsafe { GetRawInputData(input, RID_INPUT, null_mut(), &mut size, header_size) };
        if result != 0 || size < header_size || size > 1024 * 1024 {
            return vec![];
        }
        let mut buffer = vec![0u8; size as usize];
        let result = unsafe {
            GetRawInputData(
                input,
                RID_INPUT,
                buffer.as_mut_ptr().cast(),
                &mut size,
                header_size,
            )
        };
        if result < header_size || result as usize > buffer.len() {
            return vec![];
        }
        buffer.truncate(result as usize);
        let header = unsafe { read_unaligned(buffer.as_ptr().cast::<RAWINPUTHEADER>()) };
        // The low-level mouse hook already handles standard mouse messages.
        if header.dwType != RIM_TYPEHID {
            return vec![];
        }
        let Some(hid) = buffer.get(offset_of!(RAWINPUT, data)..) else {
            return vec![];
        };
        let Some(report_size) = hid
            .get(..4)
            .map(|bytes| u32::from_ne_bytes(bytes.try_into().unwrap()) as usize)
        else {
            return vec![];
        };
        let Some(report_count) = hid
            .get(4..8)
            .map(|bytes| u32::from_ne_bytes(bytes.try_into().unwrap()) as usize)
        else {
            return vec![];
        };
        let Some(end) = report_count
            .checked_mul(report_size)
            .and_then(|size| size.checked_add(8))
        else {
            return vec![];
        };
        let Some(reports) = hid.get(8..end).filter(|_| report_size != 0) else {
            return vec![];
        };
        let Some(device) = self
            .devices
            .entry(header.hDevice as usize)
            .or_insert_with(|| Device::load(header.hDevice))
        else {
            return vec![];
        };
        let mut events = vec![];
        for report in reports.chunks_exact(report_size) {
            device.apply(report, &mut events);
        }
        events
    }
}
