use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;

use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    ShowHide,
    WindowMode,
    DialDigital,
    DialAnalog,
    DialFlip,
    StartPause,
    Settings,
    /// 显示器插拔 / 分辨率变化
    DisplaysChanged,
    Quit,
}

const WM_TRAY: u32 = 0x0400 + 1;
const WM_TIP: u32 = 0x0400 + 2;
const WM_DISPLAYCHANGE: u32 = 0x007E;

const CMD_SHOW: usize = 1;
const CMD_WINDOW: usize = 2;
const CMD_DIGITAL: usize = 3;
const CMD_ANALOG: usize = 4;
const CMD_FLIP: usize = 5;
const CMD_POMO: usize = 6;
const CMD_SETTINGS: usize = 7;
const CMD_QUIT: usize = 8;

struct Shared {
    tx: Sender<Action>,
    egui: egui::Context,
}

static SHARED: Mutex<Option<Shared>> = Mutex::new(None);

/// 内置托盘图标（32x32 单色表盘，DIB 格式）
const ICON: &[u8] = include_bytes!("../assets/tray_icon.bin");

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn send_action(act: Action) {
    if let Ok(g) = SHARED.lock() {
        if let Some(s) = g.as_ref() {
            let _ = s.tx.send(act);
            s.egui.request_repaint();
        }
    }
}

fn emit(cmd: usize) {
    let act = match cmd {
        CMD_SHOW => Action::ShowHide,
        CMD_WINDOW => Action::WindowMode,
        CMD_DIGITAL => Action::DialDigital,
        CMD_ANALOG => Action::DialAnalog,
        CMD_FLIP => Action::DialFlip,
        CMD_POMO => Action::StartPause,
        CMD_SETTINGS => Action::Settings,
        CMD_QUIT => Action::Quit,
        _ => return,
    };
    send_action(act);
}


/// 直接调系统接口隐藏/显示主窗口。
/// 不用 egui 的 Visible 命令，因为窗口一旦隐藏，egui 就不跑界面逻辑了，
/// 导致再也收不到“显示”这个指令。
#[cfg(windows)]
pub fn toggle_main_window() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_HIDE, SW_SHOW,
    };
    unsafe {
        let title = wide("CClock");
        let h = FindWindowW(std::ptr::null(), title.as_ptr());
        if h as isize == 0 {
            return;
        }
        let visible = IsWindowVisible(h) != 0;
        if visible {
            ShowWindow(h, SW_HIDE);
        } else {
            ShowWindow(h, SW_SHOW);
            let _ = SetForegroundWindow(h);
        }
    }
}

#[cfg(not(windows))]
pub fn toggle_main_window() {}

pub struct Tray {
    hwnd: isize,
    rx: Receiver<Action>,
}

impl Tray {
    pub fn poll(&self) -> Vec<Action> {
        let mut out = Vec::new();
        while let Ok(a) = self.rx.try_recv() {
            out.push(a);
        }
        out
    }

    pub fn set_tooltip(&self, s: &str) {
        if self.hwnd == 0 {
            return;
        }
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;
            let v: Vec<u16> = s.encode_utf16().take(120).collect();
            let boxed = Box::new(v);
            unsafe {
                let _ = PostMessageW(
                    self.hwnd as *mut _,
                    WM_TIP,
                    Box::into_raw(boxed) as usize,
                    0,
                );
            }
        }
        #[cfg(not(windows))]
        let _ = s;
    }
}

#[cfg(windows)]
unsafe fn show_menu(hwnd: *mut std::ffi::c_void) {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW, SetForegroundWindow,
        TrackPopupMenu, MF_SEPARATOR, MF_STRING, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON,
        WM_NULL,
    };

    let menu = CreatePopupMenu();
    if menu as isize == 0 {
        return;
    }

    let entries: [(usize, &str); 11] = [
        (CMD_SHOW, "显示 / 隐藏"),
        (CMD_WINDOW, "窗口模式 / 全屏"),
        (0, ""),
        (CMD_DIGITAL, "表盘：数字"),
        (CMD_ANALOG, "表盘：指针"),
        (CMD_FLIP, "表盘：翻页"),
        (0, ""),
        (CMD_POMO, "开始 / 暂停番茄钟"),
        (CMD_SETTINGS, "设置"),
        (0, ""),
        (CMD_QUIT, "退出"),
    ];

    for (id, label) in entries {
        if id == 0 {
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        } else {
            let w = wide(label);
            AppendMenuW(menu, MF_STRING, id, w.as_ptr());
        }
    }

    let _ = SetForegroundWindow(hwnd);
    let mut pt: POINT = std::mem::zeroed();
    let _ = GetCursorPos(&mut pt);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_LEFTALIGN,
        pt.x,
        pt.y,
        0,
        hwnd,
        std::ptr::null(),
    );
    let _ = PostMessageW(hwnd, WM_NULL, 0, 0);
    let _ = DestroyMenu(menu);

    if cmd == CMD_SHOW as i32 {
        toggle_main_window();
    } else if cmd > 0 {
        emit(cmd as usize);
    }
}

#[cfg(windows)]
unsafe fn update_tip(hwnd: *mut std::ffi::c_void, text: &[u16]) {
    use windows_sys::Win32::UI::Shell::{Shell_NotifyIconW, NIF_TIP, NIM_MODIFY, NOTIFYICONDATAW};

    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_TIP;
    for (i, c) in text.iter().take(127).enumerate() {
        nid.szTip[i] = *c;
    }
    Shell_NotifyIconW(NIM_MODIFY, &nid);
}

#[cfg(windows)]
unsafe extern "system" fn wndproc(
    hwnd: *mut std::ffi::c_void,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, WM_LBUTTONUP, WM_RBUTTONUP,
    };

    match msg {
        WM_TRAY => {
            let ev = lparam as u32;
            if ev == WM_RBUTTONUP || ev == WM_LBUTTONUP {
                show_menu(hwnd);
            }
            0
        }
        WM_DISPLAYCHANGE => {
            send_action(Action::DisplaysChanged);
            0
        }
        WM_TIP => {
            let ptr = wparam as *mut Vec<u16>;
            if !ptr.is_null() {
                let v = *Box::from_raw(ptr);
                update_tip(hwnd, &v);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// 在独立线程里建一个隐藏窗口 + 托盘图标 + 自己的消息循环，
/// 这样不依赖主程序的窗口循环，菜单点击一定能收到。
pub fn spawn(ctx: egui::Context) -> Tray {
    let (tx, rx) = channel::<Action>();
    let (htx, hrx) = channel::<isize>();

    #[cfg(windows)]
    {
        std::thread::spawn(move || unsafe {
            use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
            use windows_sys::Win32::UI::Shell::{
                Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NOTIFYICONDATAW,
            };
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                CreateIconFromResourceEx, CreateWindowExW, DispatchMessageW, GetMessageW,
                RegisterClassW, TranslateMessage, MSG, WNDCLASSW,
            };

            if let Ok(mut g) = SHARED.lock() {
                *g = Some(Shared {
                    tx: tx.clone(),
                    egui: ctx.clone(),
                });
            }

            let hinstance = GetModuleHandleW(std::ptr::null());
            let class = wide("CClockTrayWin32Class");
            let mut wc: WNDCLASSW = std::mem::zeroed();
            wc.lpfnWndProc = Some(wndproc);
            wc.hInstance = hinstance;
            wc.lpszClassName = class.as_ptr();
            RegisterClassW(&wc);

            let title = wide("CClockTrayWin32Title");
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );
            if hwnd as isize == 0 {
                let _ = htx.send(0);
                return;
            }

            let hicon = CreateIconFromResourceEx(
                ICON.as_ptr(),
                ICON.len() as u32,
                1,
                0x0003_0000,
                32,
                32,
                0,
            );

            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY;
            nid.hIcon = hicon;
            for (i, c) in wide("CClock").iter().take(127).enumerate() {
                nid.szTip[i] = *c;
            }
            Shell_NotifyIconW(NIM_ADD, &nid);

            let _ = htx.send(hwnd as isize);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
    }

    #[cfg(not(windows))]
    {
        let _ = ctx;
        let _ = htx.send(0);
    }

    let hwnd = hrx.recv().unwrap_or(0);
    Tray { hwnd, rx }
}
