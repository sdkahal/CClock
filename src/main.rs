#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clock;
mod config;
mod platform;
mod theme;
mod ui;

use std::path::PathBuf;
use std::time::Duration;

use chrono::{Local, Timelike};
use eframe::egui;

struct App {
    cfg: config::Config,
    cfg_path: PathBuf,
    flip: clock::flip::FlipState,
    open_settings: bool,
}

impl App {
    fn new(cfg: config::Config, cfg_path: PathBuf) -> Self {
        Self {
            cfg,
            cfg_path,
            flip: clock::flip::FlipState::new(),
            open_settings: false,
        }
    }

    fn cycle_dial(&mut self) {
        self.cfg.dial = match self.cfg.dial.as_str() {
            "digital" => "analog".to_owned(),
            "analog" => "flip".to_owned(),
            _ => "digital".to_owned(),
        };
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let before = self.cfg.clone();

        // 快捷键：F1 开关设置面板，F2 循环切表盘
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            self.open_settings = !self.open_settings;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F2)) {
            self.cycle_dial();
        }
        if !self.open_settings && ctx.input(|i| i.pointer.secondary_clicked()) {
            self.open_settings = true;
        }

        let now = Local::now();
        let pal = theme::resolve(&self.cfg);
        let rect = ctx.screen_rect();
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.rect_filled(rect, egui::CornerRadius::ZERO, pal.bg);

        let disp_hour = if self.cfg.hour24 {
            now.hour()
        } else {
            let h = now.hour() % 12;
            if h == 0 {
                12
            } else {
                h
            }
        };
        let t_now = ctx.input(|i| i.time);
        self.flip.tick(disp_hour, now.minute(), t_now);

        let short = rect.width().min(rect.height());
        let sub_ms = (now.nanosecond() / 1_000_000) as u64;
        clock::draw(&clock::Ctx {
            painter: &painter,
            rect,
            short,
            pal,
            cfg: &self.cfg,
            now,
            flip: &self.flip,
        });

        if self.open_settings {
            ui::settings_window(ctx, &mut self.open_settings, &mut self.cfg);
        }

        if self.cfg != before {
            self.cfg.save(&self.cfg_path);
        }

        // 翻牌动画期间连帧重绘，平时只在秒变时画一次
        if self.flip.animating() {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(1000 - sub_ms + 10));
        }
    }
}

fn log(msg: &str) {
    use std::io::Write;
    let path = config::exe_dir().join("CClock.log");
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 200_000 {
            let _ = std::fs::remove_file(&path);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(f, "{}", msg);
    }
}

fn setup_fonts(ctx: &egui::Context) -> Vec<String> {
    const BOLD_CANDIDATES: [&str; 3] = [
        "C:/Windows/Fonts/seguibl.ttf",
        "C:/Windows/Fonts/segoeuib.ttf",
        "C:/Windows/Fonts/arialbd.ttf",
    ];
    const CJK_CANDIDATES: [&str; 3] = [
        "C:/Windows/Fonts/simhei.ttf",
        "C:/Windows/Fonts/Deng.ttf",
        "C:/Windows/Fonts/DengXian.ttf",
    ];

    let mut fonts = egui::FontDefinitions::default();
    let defaults = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut loaded: Vec<String> = Vec::new();

    let mut load = |key: &str, cands: &[&str], loaded: &mut Vec<String>| -> Option<String> {
        for path in cands {
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert(key.to_owned(), egui::FontData::from_owned(bytes).into());
                loaded.push((*path).to_owned());
                return Some(key.to_owned());
            }
        }
        None
    };

    let bold = load("cclock_bold", &BOLD_CANDIDATES, &mut loaded);
    let cjk = load("cclock_cjk", &CJK_CANDIDATES, &mut loaded);

    // 默认字体族：粗体（数字） > 中文字体 > egui 自带
    let mut prop = defaults.clone();
    if let Some(name) = &cjk {
        prop.insert(0, name.clone());
    }
    if let Some(name) = &bold {
        prop.insert(0, name.clone());
    }
    fonts
        .families
        .insert(egui::FontFamily::Proportional, prop);

    // 中文专用族：只有一个字体，保证中英文基线一致
    let mut cjk_only = Vec::new();
    if let Some(name) = &cjk {
        cjk_only.push(name.clone());
    }
    cjk_only.extend(defaults.iter().cloned());
    fonts
        .families
        .insert(egui::FontFamily::Name(theme::CJK_FAMILY.into()), cjk_only);

    ctx.set_fonts(fonts);
    loaded
}

fn main() -> eframe::Result<()> {
    let cfg_path = config::exe_dir().join("CClock.toml");
    let mut cfg = config::Config::load(&cfg_path);

    let monitors = platform::list_monitors();
    log(&format!("--- startup: {} monitor(s)", monitors.len()));
    for m in &monitors {
        log(&format!(
            "    {} {}x{} at ({},{}) primary={}",
            m.name, m.width, m.height, m.x, m.y, m.primary
        ));
    }

    let target = platform::pick_monitor(&monitors, &cfg.monitor);
    let (px, py, pw, ph) = match &target {
        Some(m) => (m.x, m.y, m.width, m.height),
        None => (0, 0, 1280, 800),
    };
    if let Some(m) = &target {
        if cfg.monitor != m.name {
            cfg.monitor = m.name.clone();
            cfg.save(&cfg_path);
            log(&format!("--- picked monitor: {}", m.name));
        }
    }
    log(&format!("--- window: {}x{} at ({},{})", pw, ph, px, py));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("CClock")
            .with_decorations(false)
            .with_resizable(false)
            .with_inner_size([pw as f32, ph as f32])
            .with_position([px as f32, py as f32]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "CClock",
        options,
        Box::new(move |cc| {
            let loaded = setup_fonts(&cc.egui_ctx);
            log(&format!("--- fonts: {:?}", loaded));
            Ok(Box::new(App::new(cfg.clone(), cfg_path.clone())))
        }),
    )
}
