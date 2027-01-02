use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Combo {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub vk: u32,
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Pomodoro,
}

fn vk_from_name(name: &str) -> Option<u32> {
    let n = name.trim().to_ascii_lowercase();
    if n.len() == 1 {
        let ch = n.chars().next()?;
        if ch.is_ascii_alphabetic() {
            return Some(0x41 + (ch.to_ascii_uppercase() as u32 - 'A' as u32));
        }
        if ch.is_ascii_digit() {
            return Some(0x30 + (ch as u32 - '0' as u32));
        }
        return None;
    }
    if let Some(rest) = n.strip_prefix("num") {
        if let Ok(d) = rest.parse::<u32>() {
            if d <= 9 {
                return Some(0x30 + d);
            }
        }
    }
    if let Some(rest) = n.strip_prefix('f') {
        if let Ok(d) = rest.parse::<u32>() {
            if (1..=12).contains(&d) {
                return Some(0x6F + d);
            }
        }
    }
    None
}

fn vk_name(vk: u32) -> String {
    match vk {
        0x41..=0x5A => ((vk as u8) as char).to_string(),
        0x30..=0x39 => ((vk as u8) as char).to_string(),
        0x70..=0x7B => format!("F{}", vk - 0x6F),
        _ => "?".to_owned(),
    }
}

impl Combo {
    pub fn parse(s: &str) -> Self {
        let mut c = Combo {
            ctrl: false,
            alt: false,
            shift: false,
            vk: 0,
        };
        for part in s.split('+') {
            match part.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "control" => c.ctrl = true,
                "alt" => c.alt = true,
                "shift" => c.shift = true,
                "" => {}
                other => {
                    if let Some(vk) = vk_from_name(other) {
                        c.vk = vk;
                    }
                }
            }
        }
        if c.vk == 0 {
            c.vk = 0x50;
        }
        c
    }

    pub fn text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_owned());
        }
        if self.alt {
            parts.push("Alt".to_owned());
        }
        if self.shift {
            parts.push("Shift".to_owned());
        }
        parts.push(vk_name(self.vk));
        parts.join("+")
    }

    pub fn from_egui(key: egui::Key, m: egui::Modifiers) -> Option<Self> {
        let vk = vk_from_name(&format!("{:?}", key))?;
        Some(Combo {
            ctrl: m.ctrl,
            alt: m.alt,
            shift: m.shift,
            vk,
        })
    }
}

#[cfg(windows)]
fn is_down(c: &Combo) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    if c.vk == 0 {
        return false;
    }
    unsafe {
        let down = |vk: i32| GetAsyncKeyState(vk) as u16 & 0x8000 != 0;
        if down(0x11) != c.ctrl || down(0x12) != c.alt || down(0x10) != c.shift {
            return false;
        }
        down(c.vk as i32)
    }
}

#[cfg(not(windows))]
fn is_down(_c: &Combo) -> bool {
    false
}

/// 后台线程每 80ms 看一眼按键状态。不抢注系统热键，所以永远不会跟别的软件冲突。
pub fn spawn(
    ctx: egui::Context,
    combos: Arc<Mutex<(Combo, Combo)>>,
) -> mpsc::Receiver<Event> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut prev = (false, false);
        loop {
            std::thread::sleep(Duration::from_millis(80));
            let (a, b) = {
                let g = combos.lock().unwrap();
                (g.0, g.1)
            };
            let now = (is_down(&a), is_down(&b));
            if now.0 && !prev.0 {
                let _ = tx.send(Event::Pomodoro);
                ctx.request_repaint();
            }
            if now.1 && !prev.1 {
                // 直接切窗口：窗口藏起来后主循环就不跑了，发事件是收不到的
                crate::tray::toggle_main_window();
                ctx.request_repaint();
            }
            prev = now;
        }
    });
    rx
}
