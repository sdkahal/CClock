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

/// 开机自启：往“当前用户启动项”写一行，卸载时自动失效（绿色版的唯一系统改动）。
#[cfg(windows)]
pub fn autostart_set(enable: bool) -> bool {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let sub: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Run"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let name: Vec<u16> = "CClock".encode_utf16().chain(std::iter::once(0)).collect();

    unsafe {
        let mut key: HKEY = std::mem::zeroed();
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut key);
        if rc != 0 {
            return false;
        }
        let ok = if enable {
            let exe = std::env::current_exe().unwrap_or_default();
            let mut val: Vec<u16> = exe.to_string_lossy().encode_utf16().collect();
            val.push(0);
            RegSetValueExW(
                key,
                name.as_ptr(),
                0,
                REG_SZ,
                val.as_ptr() as *const u8,
                (val.len() * 2) as u32,
            ) == 0
        } else {
            RegDeleteValueW(key, name.as_ptr()) == 0
        };
        RegCloseKey(key);
        ok
    }
}

#[cfg(not(windows))]
pub fn autostart_set(_enable: bool) -> bool {
    false
}

/// 单实例：拿一个全局命名的互斥体，拿不到说明已经开了一个。
#[cfg(windows)]
pub fn single_instance() -> bool {
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::System::Threading::CreateMutexW;

    const ERROR_ALREADY_EXISTS: u32 = 183;
    let name: Vec<u16> = "Local\\CClock_SingleInstance"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let h = CreateMutexW(std::ptr::null(), 1, name.as_ptr());
        if h as isize == 0 {
            return true;
        }
        GetLastError() != ERROR_ALREADY_EXISTS
    }
}

#[cfg(not(windows))]
pub fn single_instance() -> bool {
    true
}

#[cfg(windows)]
pub fn message_box(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};
    let body: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let title: Vec<u16> = "CClock".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            body.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

#[cfg(not(windows))]
pub fn message_box(_text: &str) {}
