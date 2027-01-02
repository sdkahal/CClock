use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    ShowHide,
    WindowMode,
    DialDigital,
    DialAnalog,
    DialFlip,
    StartPause,
    Settings,
    Quit,
}

pub struct Tray {
    icon: TrayIcon,
    items: Vec<(String, Action)>,
}

fn make_icon() -> Option<Icon> {
    let size = 32usize;
    let mut buf = vec![0u8; size * size * 4];
    let c = 15.5f32;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let r = (dx * dx + dy * dy).sqrt();
            let mut a = 0u8;
            if r > 10.0 && r < 14.0 {
                a = 255;
            }
            if dx.abs() < 1.3 && dy < 0.0 && dy > -9.0 {
                a = 255;
            }
            if dy.abs() < 1.3 && dx > 0.0 && dx < 7.0 {
                a = 255;
            }
            let i = (y * size + x) * 4;
            buf[i] = 255;
            buf[i + 1] = 255;
            buf[i + 2] = 255;
            buf[i + 3] = a;
        }
    }
    Icon::from_rgba(buf, size as u32, size as u32).ok()
}

impl Tray {
    pub fn new() -> Option<Self> {
        let menu = Menu::new();
        let mut items: Vec<(String, Action)> = Vec::new();

        let show = MenuItem::new("显示 / 隐藏", true, None);
        let wm = MenuItem::new("窗口模式 / 全屏", true, None);
        let d1 = MenuItem::new("表盘：数字", true, None);
        let d2 = MenuItem::new("表盘：指针", true, None);
        let d3 = MenuItem::new("表盘：翻页", true, None);
        let pomo = MenuItem::new("开始 / 暂停番茄钟", true, None);
        let settings = MenuItem::new("设置", true, None);
        let quit = MenuItem::new("退出", true, None);

        items.push((show.id().0.clone(), Action::ShowHide));
        items.push((wm.id().0.clone(), Action::WindowMode));
        items.push((d1.id().0.clone(), Action::DialDigital));
        items.push((d2.id().0.clone(), Action::DialAnalog));
        items.push((d3.id().0.clone(), Action::DialFlip));
        items.push((pomo.id().0.clone(), Action::StartPause));
        items.push((settings.id().0.clone(), Action::Settings));
        items.push((quit.id().0.clone(), Action::Quit));

        let _ = menu.append(&show);
        let _ = menu.append(&wm);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&d1);
        let _ = menu.append(&d2);
        let _ = menu.append(&d3);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&pomo);
        let _ = menu.append(&settings);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit);

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("CClock")
            .with_icon(make_icon()?)
            .build()
            .ok()?;

        Some(Self { icon, items })
    }

    pub fn poll(&self) -> Vec<Action> {
        let rx = MenuEvent::receiver();
        let mut out = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            for (id, act) in &self.items {
                if *id == ev.id.0 {
                    out.push(*act);
                }
            }
        }
        out
    }

    pub fn set_tooltip(&self, s: &str) {
        let _ = self.icon.set_tooltip(Some(s));
    }
}
