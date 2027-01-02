use crate::audio;
use crate::config::{Config, CustomColors};
use crate::hotkey::Combo;
use crate::platform;
use crate::theme::{self, ThemeKind};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense};

const NAV: [&str; 5] = ["时钟", "番茄钟", "主题", "快捷键", "系统"];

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

/// 从屏幕右边缘滑出的设置抽屉。
/// `anim` 由主循环推进：0 = 完全收起，1 = 完全贴边。
pub fn settings_panel(
    ctx: &egui::Context,
    open: &mut bool,
    anim: f32,
    cfg: &mut Config,
    page: &mut usize,
    capturing: &mut Option<usize>,
    monitors: &[platform::MonitorInfo],
) {
    if anim <= 0.002 && !*open {
        return;
    }

    let screen = ctx.screen_rect();
    let short = screen.width().min(screen.height());
    let w = (short * 0.60).clamp(320.0, 720.0);
    // 缓出：一出来快、收尾慢，手感更像抽屉
    let ease = 1.0 - (1.0 - anim).powi(3);
    let x = screen.right() - w * ease;
    let panel = Rect::from_min_max(pos2(x, screen.top()), pos2(x + w, screen.bottom()));
    let pal = theme::resolve(cfg);

    // 点面板以外的空白处 = 关闭。这一层在面板下面，点面板里的控件不会误触。
    if *open {
        egui::Area::new(egui::Id::new("cclock_settings_outside"))
            .fixed_pos(screen.min)
            .order(egui::Order::Middle)
            .show(ctx, |ui| {
                let (_, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                if resp.clicked() {
                    *open = false;
                }
            });
    }

    let font_title = theme::cjk_font(short * 0.030);
    let font_nav = theme::cjk_font(short * 0.026);
    let font_tip = theme::cjk_font(short * 0.017);

    egui::Area::new(egui::Id::new("cclock_settings"))
        .fixed_pos(panel.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            ui.set_min_size(panel.size());
            ui.set_max_size(panel.size());

            let head_h = short * 0.075;
            let p = ui.painter().clone();
            p.rect_filled(
                panel,
                CornerRadius {
                    nw: 16,
                    ne: 0,
                    sw: 16,
                    se: 0,
                },
                pal.bg,
            );

            // 标题 + 关闭按钮
            let head = Rect::from_min_size(panel.min, vec2(w, head_h));
            p.text(
                pos2(head.left() + short * 0.026, head.center().y),
                Align2::LEFT_CENTER,
                "设置",
                font_title.clone(),
                pal.primary,
            );
            let close_rect = Rect::from_center_size(
                pos2(head.right() - short * 0.030, head.center().y),
                vec2(short * 0.038, short * 0.038),
            );
            let close = ui.interact(close_rect, ui.id().with("close"), Sense::click());
            let cc = if close.hovered() { pal.accent } else { pal.secondary };
            p.text(close_rect.center(), Align2::CENTER_CENTER, "×", font_title.clone(), cc);
            if close.clicked() {
                *open = false;
            }

            // 底部让出番茄钟条的高度，内容不会被它压住
            let bottom_inset = short * 0.075 + short * 0.045;
            let body = Rect::from_min_max(
                pos2(panel.left(), panel.top() + head_h),
                pos2(panel.right(), panel.bottom() - bottom_inset),
            );
            let nav_w = (w * 0.28).clamp(96.0, 160.0);

            p.line_segment(
                [
                    pos2(head.left() + short * 0.020, head.bottom()),
                    pos2(head.right() - short * 0.020, head.bottom()),
                ],
                egui::Stroke::new(1.0_f32, pal.outline),
            );

            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = short * 0.014;

                    // 左侧竖排导航
                    ui.allocate_ui_with_layout(
                        vec2(nav_w, body.height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.add_space(short * 0.010);
                            let row_h = short * 0.055;
                            for (i, name) in NAV.iter().enumerate() {
                                let (rect, resp) = ui.allocate_exact_size(
                                    vec2(nav_w - short * 0.020, row_h),
                                    Sense::click(),
                                );
                                let sel = *page == i;
                                let np = ui.painter().clone();
                                let inner = rect.shrink2(vec2(0.0, row_h * 0.08));
                                if sel {
                                    np.rect_filled(inner, 8.0, pal.outline);
                                    np.rect_filled(
                                        Rect::from_min_size(
                                            pos2(inner.left(), inner.top() + row_h * 0.18),
                                            vec2(3.0, row_h * 0.64),
                                        ),
                                        1.5,
                                        pal.accent,
                                    );
                                } else if resp.hovered() {
                                    np.rect_filled(inner, 8.0, pal.outline.gamma_multiply(0.75));
                                }
                                np.text(
                                    pos2(inner.left() + short * 0.020, inner.center().y),
                                    Align2::LEFT_CENTER,
                                    name,
                                    font_nav.clone(),
                                    if sel { pal.primary } else { pal.secondary },
                                );
                                if resp.clicked() {
                                    *page = i;
                                }
                            }

                            ui.with_layout(
                                egui::Layout::bottom_up(egui::Align::Min),
                                |ui| {
                                    ui.add_space(short * 0.014);
                                    ui.label(
                                        egui::RichText::new("F1 开关 · Esc 关闭")
                                            .size(short * 0.017)
                                            .color(pal.secondary.gamma_multiply(0.75)),
                                    );
                                },
                            );
                        },
                    );

                    ui.separator();

                    // 右侧内容区（可滚动，小屏上不会被截断）
                    ui.allocate_ui_with_layout(
                        vec2(w - nav_w - short * 0.040, body.height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("cclock_settings_scroll")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.add_space(short * 0.010);
                                    match *page {
                                        0 => page_clock(ui, cfg, monitors),
                                        1 => page_pomodoro(ui, cfg),
                                        2 => page_theme(ui, cfg),
                                        3 => page_hotkey(ui, cfg, capturing),
                                        _ => page_system(ui, cfg),
                                    }
                                    ui.add_space(short * 0.020);
                                });
                        },
                    );
                });
            });

            let _ = font_tip;
        });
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
    });
    ui.checkbox(&mut cfg.show_date, "显示日期");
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
    ui.label(egui::RichText::new("选完立即把窗口搬过去，不用重启").weak());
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
    ui.label(egui::RichText::new("音量跟随系统，程序内不单独调音量").weak());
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
    ui.checkbox(
        &mut cfg.shadow_follow_time,
        "阴影随时间移动（跟着太阳位置改变方向和长短）",
    );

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
        ("C:/Windows/Fonts/georgia.ttf", "Georgia 表线"),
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
    ui.add_space(4.0);
    ui.label(egui::RichText::new("快捷键由后台监视按键实现，不会跟其他软件抢热键；").weak());
    ui.label(egui::RichText::new("代价是有约 0.1 秒延迟。").weak());
}

fn page_system(ui: &mut egui::Ui, cfg: &mut Config) {
    if ui.checkbox(&mut cfg.autostart, "开机自动启动").changed() {
        platform::autostart_set(cfg.autostart);
    }
    ui.label(egui::RichText::new("绿色版唯一会写系统的地方：当前用户的启动项").weak());
    ui.separator();
    ui.label(format!("版本 {}", env!("CARGO_PKG_VERSION")));
    ui.label(egui::RichText::new("托盘图标：右键可切表盘、开关窗口模式、退出").weak());
    ui.label(egui::RichText::new("退出请在托盘菜单里点「退出」").weak());
    ui.separator();
    ui.label("配置文件");
    let path = crate::config::exe_dir().join("CClock.toml");
    ui.label(egui::RichText::new(path.display().to_string()).weak());
    if ui.button("打开所在文件夹").clicked() {
        if let Some(dir) = path.parent() {
            let _ = std::process::Command::new("explorer").arg(dir).spawn();
        }
    }
}
