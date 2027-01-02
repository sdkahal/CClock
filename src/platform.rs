use windows_sys::Win32::Foundation::{BOOL, LPARAM, RECT, TRUE};
use windows_sys::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};

/// winuser.h 里的 MONITORINFOF_PRIMARY
const MONITORINFOF_PRIMARY: u32 = 0x0000_0001;

#[derive(Debug, Clone)]
pub struct MonitorInfo {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub primary: bool,
}

unsafe extern "system" fn collect_monitor(
    hmon: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let list = &mut *(data as *mut Vec<MonitorInfo>);
    let mut info: MONITORINFOEXW = std::mem::zeroed();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmon, &mut info as *mut MONITORINFOEXW as *mut _) != 0 {
        let r = info.monitorInfo.rcMonitor;
        let name = String::from_utf16_lossy(&info.szDevice)
            .trim_end_matches('\0')
            .to_string();
        list.push(MonitorInfo {
            name,
            x: r.left,
            y: r.top,
            width: r.right - r.left,
            height: r.bottom - r.top,
            primary: (info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY) != 0,
        });
    }
    TRUE
}

/// 枚举所有显示器，坐标是物理像素（虚拟桌面坐标系）。
pub fn list_monitors() -> Vec<MonitorInfo> {
    let mut list: Vec<MonitorInfo> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(collect_monitor),
            &mut list as *mut _ as isize,
        );
    }
    list
}

/// 优先用配置里指定的那块；没指定或找不到时挑非主屏的第一块；只剩主屏就用主屏。
pub fn pick_monitor(list: &[MonitorInfo], wanted: &str) -> Option<MonitorInfo> {
    if !wanted.is_empty() {
        if let Some(m) = list.iter().find(|m| m.name.eq_ignore_ascii_case(wanted)) {
            return Some(m.clone());
        }
    }
    list.iter()
        .find(|m| !m.primary)
        .cloned()
        .or_else(|| list.first().cloned())
}
