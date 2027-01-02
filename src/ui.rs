use crate::audio;
use crate::config::{Config, CustomColors};
use crate::hotkey::Combo;
use crate::platform;
use crate::theme::{self, ThemeKind};
use eframe::egui;

fn dial_label(id: &str) -> &'static str {
    match id {
        "analog" => "指针",
        "flip" => "翻页",
        _ => "数字",
    }
}

fn color_row(ui: &mut egui::Ui, name: &str, c: &mut egui::Color32) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(name);
        changed = ui.color_edit_button_srgba(c).changed();
    });
    changed
}

pub fn settings_window(
    ctx: &egui::Context,
    open: &mut bool,
    cfg: &mut Config,
    page: &mut usize,
    capturing: &mut Option<usize>,
    monitors: &[platform::MonitorInfo],
) {
    let mut is_open = *open;
    egui::Window::new("设置")
        .open(&mut is_open)
        .collapsible(false)
        .resizable(false)
        .default_width(470.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (i, name) in ["时钟", "番茄钟", "主题", "快捷键", "系统"].iter().enumerate() {
                    if ui.selectable_label(*page == i, *name).clicked() {
                        *page = i;
                    }
                }
            });
            ui.separator();
            match *page {
                0 => page_clock(ui, cfg, monitors),
                1 => page_pomodoro(ui, cfg),
                2 => page_theme(ui, cfg),
                3 => page_hotkey(ui, cfg, capturing),
                _ => page_system(ui, cfg),
            }
            ui.separator();
            ui.label(format!(
                "配置：{}",
                crate::config::exe_dir().join("CClock.toml").display()
            ));
            ui.label("F1 设置 · F2 切表盘 · F3 番茄钟开始/暂停 · Ctrl+Alt+H 隐藏");
        });
    *open = is_open;
}

fn page_clock(ui: &mut egui::Ui, cfg: &mut Config, monitors: &[platform::MonitorInfo]) {
    egui::ComboBox::from_label("表盘")
        .selected_text(dial_label(&cfg.dial))
        .show_ui(ui, |ui| {
            for (id, name) in [("digital", "数字"), ("analog", "指针"), ("flip", "翻页")] {
                if ui.selectable_label(cfg.dial == id, name).clicked() {
                    cfg.dial = id.to_owned();
                }
            }
        });
    if cfg.dial == "flip" {
        let label = if cfg.flip_grain == "group" {
            "两个数字一起翻"
        } else {
            "单个数字翻"
        };
        egui::ComboBox::from_label("翻页方式")
            .selected_text(label)
            .show_ui(ui, |ui| {
                for (id, name) in [
                    ("digit", "单个数字翻（只翻变了的那位）"),
                    ("group", "两个数字一起翻（整块板翻）"),
                ] {
                    if ui.selectable_label(cfg.flip_grain == id, name).clicked() {
                        cfg.flip_grain = id.to_owned();
                    }
                }
            });
    }
    ui.separator();
    ui.horizontal(|ui| {
        ui.checkbox(&mut cfg.hour24, "24 小时制");
        ui.checkbox(&mut cfg.show_seconds, "显示秒");
        ui.checkbox(&mut cfg.show_date, "显示日期");
    });
    ui.checkbox(&mut cfg.burn_in_shift, "防烧屏（每 5 分钟轻微平移 2 像素）");
    ui.checkbox(&mut cfg.window_mode, "窗口模式（不铺满副屏，可拖动）");
    ui.separator();
    let label = monitors
        .iter()
        .find(|m| m.name.eq_ignore_ascii_case(&cfg.monitor))
        .map(|m| {
            format!(
                "{} · {}×{}{}",
                m.name,
                m.width,
                m.height,
                if m.primary { " · 主屏" } else { "" }
            )
        })
        .unwrap_or_else(|| format!("{}（未找到）", cfg.monitor));
    egui::ComboBox::from_label("显示器")
        .selected_text(label)
        .show_ui(ui, |ui| {
            for m in monitors {
                let text = format!(
                    "{} · {}×{}{}",
                    m.name,
                    m.width,
                    m.height,
                    if m.primary { " · 主屏" } else { "" }
                );
                if ui
                    .selectable_label(m.name.eq_ignore_ascii_case(&cfg.monitor), text)
                    .clicked()
                {
                    cfg.monitor = m.name.clone();
                }
            }
        });
    ui.label("选完立即把窗口搬过去，不用重启；只拔了一头会落到有画面的那块");
}

fn page_pomodoro(ui: &mut egui::Ui, cfg: &mut Config) {
    let p = &mut cfg.pomodoro;
    ui.add(egui::Slider::new(&mut p.focus_min, 1..=120).text("专注（分钟）"));
    ui.add(egui::Slider::new(&mut p.short_break_min, 1..=30).text("短休息（分钟）"));
    ui.add(egui::Slider::new(&mut p.long_break_min, 1..=60).text("长休息（分钟）"));
    ui.add(egui::Slider::new(&mut p.long_every, 1..=10).text("几个专注后长休息"));

    ui.separator();
    ui.label("提示音");
    ui.horizontal(|ui| {
        let shown = if cfg.sound.is_empty() {
            "内置：三声清铃".to_owned()
        } else {
            cfg.sound.clone()
        };
        ui.label(egui::RichText::new(shown).weak());
    });
    ui.horizontal(|ui| {
        if ui.button("浏览 wav").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("音频", &["wav"])
                .pick_file()
            {
                cfg.sound = path.display().to_string();
            }
        }
        if ui.button("试听").clicked() {
            audio::play(&cfg.sound);
        }
        if ui.button("用内置").clicked() {
            cfg.sound.clear();
        }
    });
    ui.add(egui::Slider::new(&mut cfg.flash_secs, 0.0..=15.0).text("遮罩闪烁（秒）"));
    ui.label("音量跟随系统，程序内不单独调音量。");
}

fn page_theme(ui: &mut egui::Ui, cfg: &mut Config) {
    ui.label("主题预设");
    ui.horizontal_wrapped(|ui| {
        for k in ThemeKind::ALL {
            if ui.selectable_label(cfg.theme == k.id(), k.label()).clicked() {
                cfg.theme = k.id().to_owned();
                cfg.custom = None;
            }
        }
    });

    ui.separator();
    ui.label("颜色（改任一项会覆盖预设）");
    let mut pal = theme::resolve(cfg);
    let mut changed = false;
    changed |= color_row(ui, "背景", &mut pal.bg);
    changed |= color_row(ui, "主字（时间）", &mut pal.primary);
    changed |= color_row(ui, "辅字（日期）", &mut pal.secondary);
    changed |= color_row(ui, "强调（按钮/进度）", &mut pal.accent);
    changed |= color_row(ui, "描边（卡片）", &mut pal.outline);
    if changed {
        cfg.custom = Some(CustomColors {
            bg: Some(theme::to_hex(pal.bg)),
            primary: Some(theme::to_hex(pal.primary)),
            secondary: Some(theme::to_hex(pal.secondary)),
            accent: Some(theme::to_hex(pal.accent)),
            outline: Some(theme::to_hex(pal.outline)),
        });
    }

    ui.separator();
    ui.add(egui::Slider::new(&mut cfg.corner_radius, 0.0..=40.0).text("圆角（基准像素）"));
    ui.add(egui::Slider::new(&mut cfg.shadow, 0.0..=1.0).text("阴影强度"));
    ui.checkbox(&mut cfg.shadow_follow_time, "阴影随时间移动（跟着太阳位置改变方向和长短）");

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui.button("恢复该主题默认").clicked() {
            cfg.custom = None;
        }
        ui.label(format!("当前：{}", ThemeKind::from_id(&cfg.theme).label()));
    });

    ui.separator();
    ui.label("字体（作用于全部文字，含中文）");
    const PRESETS: [(&str, &str); 7] = [
        ("", "默认（系统组合）"),
        ("C:/Windows/Fonts/simhei.ttf", "黑体"),
        ("C:/Windows/Fonts/Deng.ttf", "等线"),
        ("C:/Windows/Fonts/simkai.ttf", "楷体"),
        ("C:/Windows/Fonts/msyh.ttc", "微软雅黑"),
        ("C:/Windows/Fonts/consola.ttf", "Consolas 等宽"),
        ("C:/Windows/Fonts/georgia.ttf", "Georgia 衷线"),
    ];
    let current = PRESETS
        .iter()
        .find(|(p, _)| *p == cfg.font_path)
        .map(|(_, n)| (*n).to_owned())
        .unwrap_or_else(|| "自定义文件".to_owned());
    egui::ComboBox::from_label("字体")
        .selected_text(current)
        .show_ui(ui, |ui| {
            for (path, name) in PRESETS {
                if ui.selectable_label(cfg.font_path == path, name).clicked() {
                    cfg.font_path = path.to_owned();
                }
            }
        });
    ui.horizontal(|ui| {
        if ui.button("浏览字体文件").clicked() {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("字体", &["ttf", "otf", "ttc"])
                .pick_file()
            {
                cfg.font_path = p.display().to_string();
            }
        }
        if ui.button("恢复默认字体").clicked() {
            cfg.font_path.clear();
        }
    });
    ui.label(egui::RichText::new("ttc 合集只取第 1 个字重；文件被删或损坏会自动退回默认").weak());
}

fn hotkey_row(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut String,
    idx: usize,
    capturing: &mut Option<usize>,
) {
    ui.horizontal(|ui| {
        ui.label(name);
        if *capturing == Some(idx) {
            ui.label(egui::RichText::new("请按下新组合键（Esc 取消）").strong());
        } else {
            ui.label(egui::RichText::new(Combo::parse(value).text()).monospace());
            if ui.button("改键").clicked() {
                *capturing = Some(idx);
            }
        }
    });
}

fn page_hotkey(ui: &mut egui::Ui, cfg: &mut Config, capturing: &mut Option<usize>) {
    hotkey_row(ui, "开始 / 暂停番茄钟", &mut cfg.hotkey_pomodoro, 0, capturing);
    hotkey_row(ui, "显示 / 隐藏窗口", &mut cfg.hotkey_hide, 1, capturing);
    ui.add_space(6.0);
    if ui.button("恢复默认按键").clicked() {
        cfg.hotkey_pomodoro = "ctrl+alt+p".to_owned();
        cfg.hotkey_hide = "ctrl+alt+h".to_owned();
    }
    ui.label("说明：快捷键是后台监视按键实现的，不会抢注系统热键，所以不会跟其他软件冲突；");
    ui.label("代价是有约 0.1 秒延迟，并且组合键要按住约 0.1 秒才触发。");
}

fn page_system(ui: &mut egui::Ui, cfg: &mut Config) {
    if ui.checkbox(&mut cfg.autostart, "开机自动启动").changed() {
        platform::autostart_set(cfg.autostart);
    }
    ui.label("（绿色版唯一会写系统的地方：当前用户的启动项，关掉开关就会删掉）");
    ui.separator();
    ui.label(format!("版本 {}", env!("CARGO_PKG_VERSION")));
    ui.label("托盘图标：右键可切表盘、开关窗口模式、退出。");
    ui.label("关闭窗口按钮 = 收进托盘，退出请在托盘菜单里点「退出」。");
}
