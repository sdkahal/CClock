#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod bottombar;
mod clock;
mod config;
mod hotkey;
mod platform;
mod pomodoro;
mod theme;
mod tray;
mod ui;

use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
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
    capturing: Option<usize>,
    tray: tray::Tray,
    hk_rx: Option<mpsc::Receiver<hotkey::Event>>,
    combos: Arc<Mutex<(hotkey::Combo, hotkey::Combo)>>,
    monitor: (i32, i32, i32, i32),
    monitors: Vec<platform::MonitorInfo>,
    applied_window_mode: bool,
    ticks: u32,
    prev_state: State,
    prev_phase: Phase,
    hint: Option<String>,
    hint_at: Option<f64>,
    applied_font: String,
    /// 设置抽屉的滑动进度：0 = 完全收起，1 = 完全展开
    settings_anim: f32,
}

impl App {
    fn new(
        cfg: config::Config,
        cfg_path: PathBuf,
        tray: tray::Tray,
        hk_rx: mpsc::Receiver<hotkey::Event>,
        combos: Arc<Mutex<(hotkey::Combo, hotkey::Combo)>>,
        monitor: (i32, i32, i32, i32),
        monitors: Vec<platform::MonitorInfo>,
    ) -> Self {
        let mut pomo = pomodoro::Pomodoro::new(&cfg.pomodoro);
        let mut hint: Option<String> = None;
        if let Some(sp) = &cfg.saved_pomo {
            if sp.remaining_secs > 5 {
                let phase = Phase::from_id(&sp.phase);
                pomo.restore(
                    &cfg.pomodoro,
                    phase,
                    sp.done_focus,
                    sp.remaining_secs,
                );
                hint = Some(format!(
                    "上次【{}】被打断，还剩 {}，按 F3 继续",
                    phase.label(),
                    pomodoro::mmss(std::time::Duration::from_secs(sp.remaining_secs))
                ));
            }
        }
        let applied_window_mode = cfg.window_mode;
        let cfg_font = cfg.font_path.clone();
        let prev_state = pomo.state;
        let prev_phase = pomo.phase;
        Self {
            cfg,
            cfg_path,
            flip: clock::flip::FlipState::new(),
            pomo,
            open_settings: false,
            settings_page: 0,
            capturing: None,
            tray,
            hk_rx: Some(hk_rx),
            combos,
            monitor,
            monitors,
            applied_window_mode,
            ticks: 0,
            prev_state,
            prev_phase,
            hint,
            hint_at: None,
            applied_font: cfg_font,
            settings_anim: 0.0,
        }
    }

    fn cycle_dial(&mut self) {
        self.cfg.dial = match self.cfg.dial.as_str() {
            "digital" => "analog".to_owned(),
            "analog" => "flip".to_owned(),
            _ => "digital".to_owned(),
        };
    }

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

    fn accept_next(&mut self) {
        self.pomo.accept_next(&self.cfg.pomodoro);
        let cfg = &self.cfg.pomodoro;
        self.pomo.start(cfg);
    }

    fn toggle_visible(&mut self, _ctx: &egui::Context) {
        tray::toggle_main_window();
    }

    fn apply_window_mode(&self, ctx: &egui::Context) {
        let (mx, my, mw, mh) = self.monitor;
        if self.cfg.window_mode {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(640.0, 400.0)));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                mx as f32 + 60.0,
                my as f32 + 60.0,
            )));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                mw as f32, mh as f32,
            )));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                mx as f32, my as f32,
            )));
        }
    }

    fn refresh_combos(&self) {
        if let Ok(mut g) = self.combos.lock() {
            *g = (
                hotkey::Combo::parse(&self.cfg.hotkey_pomodoro),
                hotkey::Combo::parse(&self.cfg.hotkey_hide),
            );
        }
    }

    /// 显示器插拔 / 分辨率变化：重新枚举一次；
    /// 选中的那块不在了就退回主屏，但不改配置里你选的名字。
    fn on_displays_changed(&mut self, ctx: &egui::Context) {
        self.monitors = platform::list_monitors();
        log(&format!(
            "--- displays changed: {} monitor(s)",
            self.monitors.len()
        ));
        if self
            .monitors
            .iter()
            .any(|m| m.name.eq_ignore_ascii_case(&self.cfg.monitor))
        {
            return;
        }
        let fallback = self
            .monitors
            .iter()
            .find(|m| m.primary)
            .or_else(|| self.monitors.first())
            .cloned();
        if let Some(m) = fallback {
            self.monitor = (m.x, m.y, m.width, m.height);
            self.apply_window_mode(ctx);
            log(&format!("--- target monitor gone, moved to {}", m.name));
        }
    }

    fn handle_tray(&mut self, a: tray::Action, ctx: &egui::Context) {
        match a {
            tray::Action::ShowHide => self.toggle_visible(ctx),
            tray::Action::WindowMode => self.cfg.window_mode = !self.cfg.window_mode,
            tray::Action::DialDigital => self.cfg.dial = "digital".to_owned(),
            tray::Action::DialAnalog => self.cfg.dial = "analog".to_owned(),
            tray::Action::DialFlip => self.cfg.dial = "flip".to_owned(),
            tray::Action::StartPause => self.start_pause(),
            tray::Action::Settings => self.open_settings = true,
            tray::Action::DisplaysChanged => self.on_displays_changed(ctx),
            tray::Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    /// 改键：捕获下一次按键，Esc 取消
    fn handle_capture(&mut self, ctx: &egui::Context) {
        let Some(idx) = self.capturing else {
            return;
        };
        let mut assign: Option<hotkey::Combo> = None;
        let mut cancel = false;
        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed,
                    modifiers,
                    ..
                } = ev
                {
                    if !pressed {
                        continue;
                    }
                    if *key == egui::Key::Escape {
                        cancel = true;
                        continue;
                    }
                    if let Some(c) = hotkey::Combo::from_egui(*key, *modifiers) {
                        assign = Some(c);
                    }
                }
            }
        });
        if let Some(c) = assign {
            let txt = c.text().to_lowercase();
            if idx == 0 {
                self.cfg.hotkey_pomodoro = txt;
            } else {
                self.cfg.hotkey_hide = txt;
            }
            self.refresh_combos();
            self.capturing = None;
        } else if cancel {
            self.capturing = None;
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let before = self.cfg.clone();
        let before_pomo = self.cfg.pomodoro.clone();

        // 改键捕获期间，不响应其他快捷键
        if self.capturing.is_some() {
            self.handle_capture(ctx);
        } else {
            if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
                self.open_settings = !self.open_settings;
            }
            if ctx.input(|i| i.key_pressed(egui::Key::F2)) {
                self.cycle_dial();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::F3)) {
                self.start_pause();
            }
            // Esc 关抽屉；但提醒遮罩在的时候让给它，避免一按关两个
            if self.open_settings
                && self.pomo.state != State::Alerting
                && ctx.input(|i| i.key_pressed(egui::Key::Escape))
            {
                self.open_settings = false;
            }
        }

        // 抽屉滑动：每帧推进一点，约 0.22 秒走完；滑到位就停，不再连帧
        let target = if self.open_settings { 1.0 } else { 0.0 };
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
        let step = dt / 0.22;
        if self.settings_anim < target {
            self.settings_anim = (self.settings_anim + step).min(1.0);
        } else if self.settings_anim > target {
            self.settings_anim = (self.settings_anim - step).max(0.0);
        }
        let settings_sliding = self.settings_anim != target;

        // 托盘菜单
        let acts = self.tray.poll();
        for a in acts {
            self.handle_tray(a, ctx);
        }

        // 全局快捷键
        let mut hk: Vec<hotkey::Event> = Vec::new();
        if let Some(rx) = &self.hk_rx {
            while let Ok(e) = rx.try_recv() {
                hk.push(e);
            }
        }
        for e in hk {
            match e {
                hotkey::Event::Pomodoro => self.start_pause(),
            }
        }

        // 换了字体：重新加载整套字体
        if self.cfg.font_path != self.applied_font {
            self.applied_font = self.cfg.font_path.clone();
            let loaded = setup_fonts(ctx, &self.cfg.font_path);
            log(&format!("--- fonts reloaded: {:?}", loaded));
        }

        // 让窗口始终待在设置里选中的那块屏上。
        // 比的是“窗口现在在哪”而不是“配置变没变”，所以副屏拔掉又插回来时
        // 会自动搬回去，不用先去选一次其他屏。
        let want = self
            .monitors
            .iter()
            .find(|m| m.name.eq_ignore_ascii_case(&self.cfg.monitor))
            .map(|m| (m.x, m.y, m.width, m.height));
        if let Some(r) = want {
            if r != self.monitor {
                self.monitor = r;
                self.apply_window_mode(ctx);
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }

        // 窗口模式切换
        if self.cfg.window_mode != self.applied_window_mode {
            self.applied_window_mode = self.cfg.window_mode;
            self.apply_window_mode(ctx);
        }
        // 小窗下拖拽空白处移动（无边框窗口不自带拖动）
        if self.cfg.window_mode
            && ctx.input(|i| i.pointer.primary_pressed())
            && !ctx.wants_pointer_input()
            && !self.open_settings
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        // 计时
        if let Some(_ended) = self.pomo.tick() {
            audio::play(&self.cfg.sound);
        }

        let now = Local::now();
        let pal = theme::resolve(&self.cfg);
        let rect = ctx.screen_rect();
        let short = rect.width().min(rect.height());
        let painter = ctx.layer_painter(egui::LayerId::background());
        painter.rect_filled(rect, egui::CornerRadius::ZERO, pal.bg);

        // 防烧屏：每 5 分钟把整个钟面平移 2 像素，四个方向轮流
        let clock_rect = if self.cfg.burn_in_shift {
            let amp = 2.0_f32;
            match ((now.hour() * 60 + now.minute()) / 5) % 4 {
                0 => rect.translate(egui::vec2(0.0, -amp)),
                1 => rect.translate(egui::vec2(amp, 0.0)),
                2 => rect.translate(egui::vec2(0.0, amp)),
                _ => rect.translate(egui::vec2(-amp, 0.0)),
            }
        } else {
            rect
        };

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
        self.flip.tick(disp_hour, now.minute(), now.second(), t_now);

        clock::draw(&clock::Ctx {
            ctx,
            painter: &painter,
            rect: clock_rect,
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

        // 上次被打断的提示：在顶部显示 12 秒
        if let Some(text) = self.hint.clone() {
            let start = *self.hint_at.get_or_insert(t_now);
            if t_now - start > 12.0 {
                self.hint = None;
                self.hint_at = None;
            } else {
                let font = theme::cjk_font(short * 0.023);
                let g = painter.layout_no_wrap(text, font, pal.primary);
                let bw = g.size().x + short * 0.05;
                let bh = g.size().y + short * 0.022;
                let box_rect = egui::Rect::from_center_size(
                    egui::pos2(rect.center().x, rect.top() + short * 0.085),
                    egui::vec2(bw, bh),
                );
                painter.rect_filled(box_rect, bh * 0.5, pal.outline);
                painter.galley(
                    egui::pos2(
                        box_rect.center().x - g.size().x * 0.5,
                        box_rect.center().y - g.size().y * 0.5,
                    ),
                    g,
                    pal.primary,
                );
            }
        }

        // 提醒遮罩：闪完后直接全黑
        if self.pomo.state == State::Alerting {
            let flash = self.cfg.flash_secs.max(0.0);
            let flashing = self.pomo.flashing(flash);
            let elapsed = self.pomo.alert_elapsed();
            let alpha = if flashing {
                0.50 + 0.22 * (elapsed * std::f32::consts::TAU * 2.0).sin()
            } else {
                1.0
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

            if let Some(act) =
                bottombar::alert(ctx, &pal, short, &title, &sub, &next_label, alpha)
            {
                match act {
                    bottombar::AlertAction::Next => {
                        audio::stop();
                        self.accept_next();
                    }
                    bottombar::AlertAction::Later => {
                        audio::stop();
                        self.pomo.snooze(&self.cfg.pomodoro, 5);
                    }
                    bottombar::AlertAction::Dismiss => {
                        audio::stop();
                        self.pomo.dismiss(&self.cfg.pomodoro);
                    }
                }
            }
        }

        if self.open_settings || self.settings_anim > 0.002 {
            ui::settings_panel(
                ctx,
                &mut self.open_settings,
                self.settings_anim,
                &mut self.cfg,
                &mut self.settings_page,
                &mut self.capturing,
                &self.monitors,
            );
        }

        // 番茄钟快照：只在状态或阶段变化时写一次，不每秒落盘
        if self.pomo.state != self.prev_state || self.pomo.phase != self.prev_phase {
            self.prev_state = self.pomo.state;
            self.prev_phase = self.pomo.phase;
            self.cfg.saved_pomo = self.pomo.snapshot().map(|(ph, done, rem)| config::SavedPomo {
                phase: ph.id().to_owned(),
                done_focus: done,
                remaining_secs: rem,
                at: now.timestamp(),
            });
        }

        if self.cfg.pomodoro != before_pomo {
            let p = self.cfg.pomodoro.clone();
            self.pomo.refresh_idle(&p);
        }
        if self.cfg.hotkey_pomodoro != before.hotkey_pomodoro
            || self.cfg.hotkey_hide != before.hotkey_hide
        {
            self.refresh_combos();
        }
        if self.cfg != before {
            self.cfg.save(&self.cfg_path);
        }

        // 托盘悬停提示：每秒刷新一次
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks % 5 == 0 {
            {
                let tip = match self.pomo.state {
                    State::Running => format!(
                        "CClock {}\n{} 中 {}",
                        now.format("%H:%M"),
                        self.pomo.phase.label(),
                        pomodoro::mmss(self.pomo.remaining())
                    ),
                    _ => format!("CClock {}", now.format("%H:%M")),
                };
                self.tray.set_tooltip(&tip.replace('\n', " · "));
            }
        }

        // 重绘调度：闪烁时连帧，其余每秒一次
        let sub_ms = (now.nanosecond() / 1_000_000) as u64;
        if settings_sliding
            || self.flip.animating()
            || self.pomo.flashing(self.cfg.flash_secs.max(0.0))
        {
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

/// 从磁盘读一个字体文件加进 fonts。只接受 TrueType / OpenType 头，
/// 非法或读不到就返回 None（然后自然回退到系统字体）。
fn load_font_file(
    fonts: &mut egui::FontDefinitions,
    key: &str,
    path: &str,
    loaded: &mut Vec<String>,
) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let ok = bytes.len() > 12
        && (bytes.starts_with(b"ttcf")
            || bytes.starts_with(b"OTTO")
            || bytes.starts_with(b"true")
            || bytes.starts_with(b"typ1")
            || bytes.starts_with(&[0x00, 0x01, 0x00, 0x00]));
    if !ok {
        return None;
    }
    fonts
        .font_data
        .insert(key.to_owned(), egui::FontData::from_owned(bytes).into());
    loaded.push(path.to_owned());
    Some(key.to_owned())
}

fn first_readable(
    fonts: &mut egui::FontDefinitions,
    key: &str,
    cands: &[&str],
    loaded: &mut Vec<String>,
) -> Option<String> {
    for path in cands {
        if let Some(k) = load_font_file(fonts, key, path, loaded) {
            return Some(k);
        }
    }
    None
}

fn setup_fonts(ctx: &egui::Context, font_path: &str) -> Vec<String> {
    const BOLD_CANDIDATES: [&str; 3] = [
        "C:/Windows/Fonts/seguibl.ttf",
        "C:/Windows/Fonts/segoeuib.ttf",
        "C:/Windows/Fonts/arialbd.ttf",
    ];
    const CJK_CANDIDATES: [&str; 4] = [
        "C:/Windows/Fonts/simhei.ttf",
        "C:/Windows/Fonts/Deng.ttf",
        "C:/Windows/Fonts/DengXian.ttf",
        "C:/Windows/Fonts/msyh.ttc",
    ];

    let mut fonts = egui::FontDefinitions::default();
    let defaults = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mut loaded: Vec<String> = Vec::new();

    // 用户选的字体排在最前；它缺哪个字就用后面的字体补
    let chosen = if font_path.trim().is_empty() {
        None
    } else {
        load_font_file(&mut fonts, "cclock_user", font_path, &mut loaded)
    };
    let bold = first_readable(&mut fonts, "cclock_bold", &BOLD_CANDIDATES, &mut loaded);
    let cjk = first_readable(&mut fonts, "cclock_cjk", &CJK_CANDIDATES, &mut loaded);

    // 普通字体族：用户字体 > 粗体（数字） > 中文字体 > egui 自带
    let mut prop: Vec<String> = Vec::new();
    if let Some(n) = &chosen {
        prop.push(n.clone());
    }
    if let Some(n) = &bold {
        prop.push(n.clone());
    }
    if let Some(n) = &cjk {
        prop.push(n.clone());
    }
    prop.extend(defaults.iter().cloned());
    fonts.families.insert(egui::FontFamily::Proportional, prop);

    // 日期/问候专用族：用户字体 > 中文字体 > 自带（保证中英文基线一致）
    let mut cjk_family: Vec<String> = Vec::new();
    if let Some(n) = &chosen {
        cjk_family.push(n.clone());
    }
    if let Some(n) = &cjk {
        cjk_family.push(n.clone());
    }
    cjk_family.extend(defaults.iter().cloned());
    fonts
        .families
        .insert(egui::FontFamily::Name(theme::CJK_FAMILY.into()), cjk_family);

    ctx.set_fonts(fonts);
    loaded
}

fn main() -> eframe::Result<()> {
    let cfg_path = config::exe_dir().join("CClock.toml");
    let mut cfg = config::Config::load(&cfg_path);

    if !platform::single_instance() {
        platform::message_box("CClock 已经在运行了（看右下角托盘图标）。");
        return Ok(());
    }

    audio::ensure_builtin();

    // 开机自启开着就把当前路径重新写一遍，避免 exe 被挪了位置后失效
    if cfg.autostart {
        platform::autostart_set(true);
    }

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

    let monitor = (px, py, pw, ph);

    let (win_w, win_h) = if cfg.window_mode {
        (640.0, 400.0)
    } else {
        (pw as f32, ph as f32)
    };
    let (win_x, win_y) = if cfg.window_mode {
        (px as f32 + 60.0, py as f32 + 60.0)
    } else {
        (px as f32, py as f32)
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("CClock")
            .with_decorations(false)
            .with_resizable(false)
            .with_inner_size([win_w, win_h])
            .with_position([win_x, win_y]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "CClock",
        options,
        Box::new(move |cc| {
            let loaded = setup_fonts(&cc.egui_ctx, &cfg.font_path);
            log(&format!("--- fonts: {:?}", loaded));

            let combos = Arc::new(Mutex::new((
                hotkey::Combo::parse(&cfg.hotkey_pomodoro),
                hotkey::Combo::parse(&cfg.hotkey_hide),
            )));
            let hk_rx = hotkey::spawn(cc.egui_ctx.clone(), combos.clone());
            let tray = tray::spawn(cc.egui_ctx.clone());
            log("--- tray thread spawned");

            Ok(Box::new(App::new(
                cfg.clone(),
                cfg_path.clone(),
                tray,
                hk_rx,
                combos,
                monitor,
                monitors.clone(),
            )))
        }),
    )
}
