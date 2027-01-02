#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clock;
mod config;
mod platform;
mod theme;

use std::path::PathBuf;
use std::time::Duration;

use chrono::{Local, Timelike};
use eframe::egui;

struct App {
    cfg: config::Config,
    cfg_path: PathBuf,
}

impl App {
    fn new(cfg: config::Config, cfg_path: PathBuf) -> Self {
        Self { cfg, cfg_path }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let pal = theme::ThemeKind::from_id(&self.cfg.theme).palette();
        let rect = ctx.screen_rect();
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.rect_filled(rect, egui::CornerRadius::ZERO, pal.bg);

        let now = Local::now();
        let short = rect.width().min(rect.height());
        clock::draw(&clock::Ctx {
            painter: &painter,
            rect,
            short,
            pal,
            cfg: &self.cfg,
            now,
        });

        // 只在秒变化时重绘，静止时 CPU 接近 0
        let sub_ms = (now.nanosecond() / 1_000_000) as u64;
        ctx.request_repaint_after(Duration::from_millis(1000 - sub_ms + 10));

        let _ = &self.cfg_path;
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

/// 从系统字体里找一个粗体（数字用）和一个中文字体（日期用）。
/// 两张表都按优先级排，找到第一个能读的就停；都找不到就用 egui 自带字体。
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
    fonts.families.insert(
        egui::FontFamily::Name(theme::CJK_FAMILY.into()),
        cjk_only,
    );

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
