#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod bottombar;
mod clock;
mod config;
mod platform;
mod pomodoro;
mod theme;
mod ui;

use std::path::PathBuf;
use std::time::Duration;

use chrono::{Local, Timelike};
use eframe::egui;
use pomodoro::{Phase, State};

struct App {
    cfg: config::Config,
    cfg_path: PathBuf,
    flip: clock::flip::FlipState,
    pomo: pomodoro::Pomodoro,
    open_settings: bool,
    settings_page: usize,
}

impl App {
    fn new(cfg: config::Config, cfg_path: PathBuf) -> Self {
        let pomo = pomodoro::Pomodoro::new(&cfg.pomodoro);
        Self {
            cfg,
            cfg_path,
            flip: clock::flip::FlipState::new(),
            pomo,
            open_settings: false,
            settings_page: 0,
        }
    }

    fn cycle_dial(&mut self) {
        self.cfg.dial = match self.cfg.dial.as_str() {
            "digital" => "analog".to_owned(),
            "analog" => "flip".to_owned(),
            _ => "digital".to_owned(),
        };
    }

    /// 开始 / 暂停 / 继续 / 收下提醒
    fn start_pause(&mut self) {
        let cfg = &self.cfg.pomodoro;
        match self.pomo.state {
            State::Idle => self.pomo.start(cfg),
            State::Running => self.pomo.pause(),
            State::Paused => self.pomo.resume(),
            State::Alerting => {
                self.pomo.accept_next(cfg);
                self.pomo.start(cfg);
            }
        }
    }

    /// 提醒态：接受下一段并直接开始
    fn accept_next(&mut self) {
        self.pomo.accept_next(&self.cfg.pomodoro);
        let cfg = &self.cfg.pomodoro;
        self.pomo.start(cfg);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let before = self.cfg.clone();
        let before_pomo = self.cfg.pomodoro.clone();

        // 快捷键：F1 设置，F2 切表盘，F3 开始/暂停
        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            self.open_settings = !self.open_settings;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F2)) {
            self.cycle_dial();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F3)) {
            self.start_pause();
        }

        // 计时：一段走完就响铃并进入提醒态
        if let Some(_ended) = self.pomo.tick() {
            audio::play(&self.cfg.sound);
        }

        let now = Local::now();
        let pal = theme::resolve(&self.cfg);
        let rect = ctx.screen_rect();
        let short = rect.width().min(rect.height());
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

        clock::draw(&clock::Ctx {
            painter: &painter,
            rect,
            short,
            pal,
            cfg: &self.cfg,
            now,
            flip: &self.flip,
        });

        // 底部条（提醒态时藏起来，让遮罩干净）
        if self.pomo.state != State::Alerting {
            if let Some(a) = bottombar::show(ctx, &self.cfg, &pal, short, &self.pomo) {
                match a {
                    bottombar::BarAction::StartPause => self.start_pause(),
                    bottombar::BarAction::Reset => self.pomo.reset(&self.cfg.pomodoro),
                }
            }
        }

        // 提醒遮罩
        if self.pomo.state == State::Alerting {
            let flash = self.cfg.flash_secs.max(0.0);
            let flashing = self.pomo.flashing(flash);
            let elapsed = self.pomo.alert_elapsed();
            let alpha = if flashing {
                0.50 + 0.22 * (elapsed * std::f32::consts::TAU * 2.0).sin()
            } else {
                0.78
            };

            let ended_focus = self.pomo.ended == Some(Phase::Focus);
            let next = self.pomo.next_phase(&self.cfg.pomodoro);
            let (title, sub, next_label) = if ended_focus {
                let mins = match next {
                    Phase::LongBreak => self.cfg.pomodoro.long_break_min,
                    Phase::ShortBreak => self.cfg.pomodoro.short_break_min,
                    Phase::Focus => self.cfg.pomodoro.focus_min,
                };
                (
                    "专注结束".to_owned(),
                    format!("休息 {} 分钟", mins),
                    "开始休息".to_owned(),
                )
            } else {
                (
                    "休息结束".to_owned(),
                    format!("开始下一个专注，{} 分钟", self.cfg.pomodoro.focus_min),
                    "开始专注".to_owned(),
                )
            };

            if let Some(act) = bottombar::alert(
                ctx,
                &pal,
                short,
                &title,
                &sub,
                &next_label,
                alpha,
            ) {
                match act {
                    bottombar::AlertAction::Next => self.accept_next(),
                    bottombar::AlertAction::Later => {
                        self.pomo.dismiss(&self.cfg.pomodoro);
                        audio::stop();
                    }
                }
            }
        }

        if self.open_settings {
            ui::settings_window(ctx, &mut self.open_settings, &mut self.cfg, &mut self.settings_page);
        }

        if self.cfg.pomodoro != before_pomo {
            let p = self.cfg.pomodoro.clone();
            self.pomo.refresh_idle(&p);
        }
        if self.cfg != before {
            self.cfg.save(&self.cfg_path);
        }

        // 重绘调度：闪烁时连帧，其余每秒一次
        let sub_ms = (now.nanosecond() / 1_000_000) as u64;
        if self.pomo.flashing(self.cfg.flash_secs.max(0.0)) {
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

    let mut prop = defaults.clone();
    if let Some(name) = &cjk {
        prop.insert(0, name.clone());
    }
    if let Some(name) = &bold {
        prop.insert(0, name.clone());
    }
    fonts.families.insert(egui::FontFamily::Proportional, prop);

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

    audio::ensure_builtin();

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
