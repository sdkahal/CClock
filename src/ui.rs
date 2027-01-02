use crate::audio;
use crate::config::{Config, CustomColors};
use crate::hotkey::Combo;
use crate::platform;
use crate::theme::{self, Palette, ThemeKind};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense};

const NAV: [&str; 5] = ["时钟", "番茄钟", "外观", "快捷键", "系统"];

fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn dial_label(id: &str) -> &'static str {
    match id {
        "analog" => "指针",
        "flip" => "翻页",
        _ => "数字",
    }
}

/// 分组小标题：字小、字淡、留白大。参考项目就是靠这个分组的，不靠横线。
fn section(ui: &mut egui::Ui, title: &str, pal: Palette, short: f32) {
    ui.add_space(short * 0.022);
    ui.label(
        egui::RichText::new(title)
            .size(short * 0.017)
            .color(pal.secondary.gamma_multiply(0.62)),
    );
    ui.add_space(short * 0.008);
}

fn note(ui: &mut egui::Ui, text: &str, pal: Palette, short: f32) {
    ui.label(
        egui::RichText::new(text)
            .size(short * 0.017)
            .color(pal.secondary.gamma_multiply(0.55)),
    );
}

/// 自绘胶囊开关：替代 egui 原生小方框。
fn toggle_row(ui: &mut egui::Ui, label: &str, value: &mut bool, pal: Palette, short: f32) {
    let row_h = short * 0.042;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::click());
    let p = ui.painter().clone();
    if resp.hovered() {
        p.rect_filled(rect, 8.0, with_alpha(pal.primary, 0.05));
    }
    p.text(
        pos2(rect.left() + short * 0.008, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        theme::cjk_font(short * 0.020),
        pal.primary,
    );

    let tw = short * 0.052;
    let th = tw * 0.56;
    let track = Rect::from_center_size(
        pos2(rect.right() - tw * 0.5 - short * 0.006, rect.center().y),
        vec2(tw, th),
    );
    let bg = if *value { pal.accent } else { pal.outline };
    p.rect_filled(track, th * 0.5, bg);
    let knob_x = if *value {
        track.right() - th * 0.5
    } else {
        track.left() + th * 0.5
    };
    p.circle_filled(pos2(knob_x, track.center().y), th * 0.40, Color32::WHITE);

    if resp.clicked() {
        *value = !*value;
    }
}

/// 主题色板：每套一张小卡，左边画它的背景色 + 强调色圆点。
fn theme_cards(ui: &mut egui::Ui, cfg: &mut Config, pal: Palette, short: f32) {
    let gap = short * 0.014;
    let card_w = (ui.available_width() - gap) * 0.5;
    let card_h = short * 0.062;
    for chunk in ThemeKind::ALL.chunks(2) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for k in chunk {
                let (rect, resp) =
                    ui.allocate_exact_size(vec2(card_w, card_h), Sense::click());
                let kp = k.palette();
                let sel = cfg.theme == k.id();
                let p = ui.painter().clone();
                if sel {
                    p.rect_filled(rect, 11.0, pal.accent);
                }
                let inner = if sel { rect.shrink(1.5) } else { rect };
                p.rect_filled(
                    inner,
                    10.0,
                    if sel {
                        kp.outline.gamma_multiply(0.85)
                    } else if resp.hovered() {
                        pal.outline.gamma_multiply(1.15)
                    } else {
                        pal.outline.gamma_multiply(0.7)
                    },
                );
                let cx = inner.left() + card_h * 0.42;
                p.circle_filled(pos2(cx, inner.center().y), card_h * 0.26, kp.bg);
                p.circle_filled(
                    pos2(cx, inner.center().y),
                    card_h * 0.13,
                    kp.accent,
                );
                p.text(
                    pos2(cx + card_h * 0.36, inner.center().y),
                    Align2::LEFT_CENTER,
                    k.label(),
                    theme::cjk_font(short * 0.018),
                    pal.primary,
                );
                if resp.clicked() {
                    cfg.theme = k.id().to_owned();
                    cfg.custom = None;
                }
            }
        });
    }
}

/// 显示器示意图：按真实坐标和宽高画方块，点哪块就搬去哪块。
fn monitor_map(
    ui: &mut egui::Ui,
    monitors: &[platform::MonitorInfo],
    selected: &str,
    pal: Palette,
    short: f32,
) -> Option<String> {
    if monitors.is_empty() {
        return None;
    }
    let min_x = monitors.iter().map(|m| m.x).min().unwrap_or(0);
    let min_y = monitors.iter().map(|m| m.y).min().unwrap_or(0);
    let max_x = monitors.iter().map(|m| m.x + m.width).max().unwrap_or(1);
    let max_y = monitors.iter().map(|m| m.y + m.height).max().unwrap_or(1);
    let vw = ((max_x - min_x) as f32).max(1.0);
    let vh = ((max_y - min_y) as f32).max(1.0);

    let h = short * 0.13;
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let k = ((area.width() - 10.0) / vw).min((h - 12.0) / vh);
    let ox = area.center().x - vw * k * 0.5;
    let oy = area.center().y - vh * k * 0.5;
    let p = ui.painter().clone();
    let mut picked: Option<String> = None;

    for (i, m) in monitors.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(
                ox + (m.x - min_x) as f32 * k,
                oy + (m.y - min_y) as f32 * k,
            ),
            vec2(m.width as f32 * k, m.height as f32 * k),
        )
        .shrink(2.0);
        let on = m.name.eq_ignore_ascii_case(selected);
        let resp = ui.interact(r, ui.id().with(("mon", i)), Sense::click());
        p.rect_filled(
            r,
            4.0,
            if on {
                pal.accent.gamma_multiply(0.35)
            } else if resp.hovered() {
                pal.outline.gamma_multiply(1.3)
            } else {
                pal.outline
            },
        );
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            format!("{}{}", i + 1, if m.primary { "主" } else { "" }),
            theme::cjk_font(short * 0.016),
            if on { pal.primary } else { pal.secondary },
        );
        if resp.clicked() {
            picked = Some(m.name.clone());
        }
    }
    picked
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
    let w = (short * 0.52).clamp(320.0, 620.0);
    // 缓出：一出来快、收尾慢，手感更像抽屉
    let ease = 1.0 - (1.0 - anim).powi(3);
    let x = screen.right() - w * ease;
    let panel = Rect::from_min_max(pos2(x, screen.top()), pos2(x + w, screen.bottom()));
    let pal = theme::resolve(cfg);
    let font_nav = theme::cjk_font(short * 0.022);

    // 暗底和面板放在同一个图层里：先铺暗底、再画面板，
    // 这样面板永远在暗底之上，不依赖图层排序（之前"点哪都关"就是排序被换导致的）。
    egui::Area::new(egui::Id::new("cclock_settings"))
        .fixed_pos(screen.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            ui.set_max_size(screen.size());

            // 关闭判定按点击坐标来，不靠某一层接收点击
            if *open {
                let click = ctx.input(|i| {
                    if i.pointer.any_click() {
                        i.pointer.interact_pos()
                    } else {
                        None
                    }
                });
                if let Some(pos) = click {
                    // 只有“点到的就是我们这层”才关：
                    // 取色器/下拉框的弹层如果伸到面板外，它在上层，这时不该关面板
                    let top_is_us = ctx
                        .layer_id_at(pos)
                        .map(|l| l.order == egui::Order::Foreground)
                        .unwrap_or(false);
                    if top_is_us && !panel.contains(pos) {
                        *open = false;
                    }
                }
            }

            let p = ui.painter().clone();
            let head_h = short * 0.105;

            // 全屏暗底
            p.rect_filled(
                screen,
                CornerRadius::ZERO,
                Color32::from_black_alpha((0.42 * anim * 255.0) as u8),
            );

            // 面板底：完全不透明，时钟不会透上来
            p.rect_filled(
                panel,
                CornerRadius {
                    nw: 20,
                    ne: 0,
                    sw: 20,
                    se: 0,
                },
                pal.bg,
            );
            // 左侧一道强调色细边 + 顶部一道极淡高光（纯装饰，不是透明）
            p.rect_filled(
                Rect::from_min_size(panel.min, vec2(2.0, panel.height())),
                CornerRadius::ZERO,
                pal.accent.gamma_multiply(0.75),
            );
            p.rect_filled(
                Rect::from_min_size(panel.min, vec2(panel.width(), 1.5)),
                CornerRadius::ZERO,
                Color32::from_white_alpha(16),
            );

            // 头部：小字大字距的英文点缀 + 中文小标题 + 圆形关闭键
            p.text(
                pos2(panel.left() + short * 0.030, panel.top() + head_h * 0.34),
                Align2::LEFT_CENTER,
                "S E T T I N G S",
                theme::cjk_font(short * 0.013),
                pal.secondary.gamma_multiply(0.55),
            );
            p.text(
                pos2(panel.left() + short * 0.030, panel.top() + head_h * 0.64),
                Align2::LEFT_CENTER,
                "设置",
                theme::cjk_font(short * 0.024),
                pal.primary,
            );

            let close_rect = Rect::from_center_size(
                pos2(panel.right() - short * 0.034, panel.top() + head_h * 0.5),
                vec2(short * 0.044, short * 0.044),
            );
            let close = ui.interact(close_rect, ui.id().with("close"), Sense::click());
            if close.hovered() {
                p.circle_filled(close_rect.center(), short * 0.022, pal.primary.gamma_multiply(0.10));
            }
            let cc = if close.hovered() { pal.primary } else { pal.secondary };
            p.text(
                close_rect.center(),
                Align2::CENTER_CENTER,
                "×",
                theme::cjk_font(short * 0.024),
                cc,
            );
            if close.clicked() {
                *open = false;
            }

            p.rect_filled(
                Rect::from_min_size(
                    pos2(panel.left() + short * 0.022, panel.top() + head_h),
                    vec2(panel.width() - short * 0.044, 1.0),
                ),
                CornerRadius::ZERO,
                pal.outline,
            );

            // 内容区直接用满剩余高度（层级已经理顺，不需要再给番茄钟条让位）
            let body = Rect::from_min_max(
                pos2(panel.left(), panel.top() + head_h),
                panel.max,
            );
            let nav_w = (w * 0.25).clamp(84.0, 132.0);

            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                ui.horizontal_top(|ui| {
                    // 左侧竖排导航
                    ui.allocate_ui_with_layout(
                        vec2(nav_w, body.height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.add_space(short * 0.016);
                            ui.spacing_mut().item_spacing.y = short * 0.006;
                            let row_h = short * 0.056;
                            for (i, name) in NAV.iter().enumerate() {
                                let (rect, resp) = ui.allocate_exact_size(
                                    vec2(nav_w - short * 0.018, row_h),
                                    Sense::click(),
                                );
                                let sel = *page == i;
                                let np = ui.painter().clone();
                                let inner = rect.shrink2(vec2(0.0, row_h * 0.10));
                                if sel {
                                    np.rect_filled(inner, 8.0, with_alpha(pal.accent, 0.16));
                                    np.rect_filled(
                                        Rect::from_min_size(
                                            pos2(inner.left(), inner.top() + row_h * 0.16),
                                            vec2(3.0, row_h * 0.56),
                                        ),
                                        1.5,
                                        pal.accent,
                                    );
                                } else if resp.hovered() {
                                    np.rect_filled(inner, 8.0, with_alpha(pal.primary, 0.06));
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
                                            .size(short * 0.015)
                                            .color(pal.secondary.gamma_multiply(0.45)),
                                    );
                                },
                            );
                        },
                    );

                    // 右侧内容区（可滚动，小屏上不会被截断）
                    ui.allocate_ui_with_layout(
                        vec2(w - nav_w - short * 0.048, body.height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = short * 0.010;
                            egui::ScrollArea::vertical()
                                .id_salt("cclock_settings_scroll")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let cw = ui.available_width();
                                    ui.spacing_mut().slider_width = (cw * 0.50).max(80.0);
                                    match *page {
                                        0 => page_clock(ui, cfg, monitors, pal, short),
                                        1 => page_pomodoro(ui, cfg, pal, short),
                                        2 => page_theme(ui, cfg, pal, short),
                                        3 => page_hotkey(ui, cfg, capturing, pal, short),
                                        _ => page_system(ui, cfg, pal, short),
                                    }
                                    ui.add_space(short * 0.024);
                                });
                        },
                    );
                });
            });
        });
}

fn page_clock(
    ui: &mut egui::Ui,
    cfg: &mut Config,
    monitors: &[platform::MonitorInfo],
    pal: Palette,
    short: f32,
) {
    section(ui, "表盘", pal, short);
    egui::ComboBox::from_id_salt("dial")
        .selected_text(dial_label(&cfg.dial))
        .width(ui.available_width() * 0.6)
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
        egui::ComboBox::from_id_salt("grain")
            .selected_text(label)
            .width(ui.available_width() * 0.6)
            .show_ui(ui, |ui| {
                for (id, name) in [
                    ("digit", "单个数字翻"),
                    ("group", "两个数字一起翻"),
                ] {
                    if ui.selectable_label(cfg.flip_grain == id, name).clicked() {
                        cfg.flip_grain = id.to_owned();
                    }
                }
            });
    }

    section(ui, "显示", pal, short);
    toggle_row(ui, "24 小时制", &mut cfg.hour24, pal, short);
    toggle_row(ui, "显示秒", &mut cfg.show_seconds, pal, short);
    toggle_row(ui, "显示日期", &mut cfg.show_date, pal, short);

    section(ui, "窗口", pal, short);
    toggle_row(ui, "防烧屏平移", &mut cfg.burn_in_shift, pal, short);
    toggle_row(ui, "窗口模式", &mut cfg.window_mode, pal, short);
    note(ui, "防烧屏：每 5 分钟整体挪 2 像素", pal, short);
    note(ui, "窗口模式：变成可拖动小窗", pal, short);

    section(ui, "显示器", pal, short);
    if let Some(name) = monitor_map(ui, monitors, &cfg.monitor, pal, short) {
        cfg.monitor = name;
    }
    for (i, m) in monitors.iter().enumerate() {
        let on = m.name.eq_ignore_ascii_case(&cfg.monitor);
        let label = format!(
            "{} · {}{}×{}",
            i + 1,
            if m.primary { "主屏 " } else { "" },
            m.width,
            m.height
        );
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), short * 0.038), Sense::click());
        let p = ui.painter().clone();
        if on {
            p.rect_filled(rect, 7.0, with_alpha(pal.accent, 0.14));
        } else if resp.hovered() {
            p.rect_filled(rect, 7.0, with_alpha(pal.primary, 0.05));
        }
        p.text(
            pos2(rect.left() + short * 0.010, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            theme::cjk_font(short * 0.018),
            if on { pal.primary } else { pal.secondary },
        );
        if resp.clicked() {
            cfg.monitor = m.name.clone();
        }
    }
    note(ui, "点方块或下面的行，窗口立刻搬过去", pal, short);
}

fn page_pomodoro(ui: &mut egui::Ui, cfg: &mut Config, pal: Palette, short: f32) {
    section(ui, "时长", pal, short);
    let p = &mut cfg.pomodoro;
    ui.add(egui::Slider::new(&mut p.focus_min, 1..=120).text("专注"));
    ui.add(egui::Slider::new(&mut p.short_break_min, 1..=30).text("短休息"));
    ui.add(egui::Slider::new(&mut p.long_break_min, 1..=60).text("长休息"));
    ui.add(egui::Slider::new(&mut p.long_every, 1..=10).text("长休息间隔"));
    note(ui, "单位：分钟；间隔 = 几个专注后给一次长休息", pal, short);

    section(ui, "提示音", pal, short);
    let shown = if cfg.sound.is_empty() {
        "内置：三声清铃".to_owned()
    } else {
        cfg.sound.clone()
    };
    ui.label(
        egui::RichText::new(shown)
            .size(short * 0.016)
            .color(pal.secondary),
    );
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

    section(ui, "提醒", pal, short);
    ui.add(egui::Slider::new(&mut cfg.flash_secs, 0.0..=15.0).text("闪烁"));
    note(ui, "单位：秒；闪完停在纯黑遮罩上等你点", pal, short);
    note(ui, "音量跟随系统，程序内不单独调", pal, short);
}

fn color_swatch(
    ui: &mut egui::Ui,
    name: &str,
    c: &mut Color32,
    pal: Palette,
    short: f32,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(name)
                .size(short * 0.018)
                .color(pal.primary),
        );
        changed = ui.color_edit_button_srgba(c).changed();
    });
    changed
}

fn page_theme(ui: &mut egui::Ui, cfg: &mut Config, pal: Palette, short: f32) {
    section(ui, "主题", pal, short);
    theme_cards(ui, cfg, pal, short);

    section(ui, "颜色", pal, short);
    let mut cur = theme::resolve(cfg);
    let mut changed = false;
    changed |= color_swatch(ui, "背景", &mut cur.bg, pal, short);
    changed |= color_swatch(ui, "主字", &mut cur.primary, pal, short);
    changed |= color_swatch(ui, "辅字", &mut cur.secondary, pal, short);
    changed |= color_swatch(ui, "强调", &mut cur.accent, pal, short);
    changed |= color_swatch(ui, "描边", &mut cur.outline, pal, short);
    if changed {
        cfg.custom = Some(CustomColors {
            bg: Some(theme::to_hex(cur.bg)),
            primary: Some(theme::to_hex(cur.primary)),
            secondary: Some(theme::to_hex(cur.secondary)),
            accent: Some(theme::to_hex(cur.accent)),
            outline: Some(theme::to_hex(cur.outline)),
        });
    }
    if ui.button("恢复该主题默认配色").clicked() {
        cfg.custom = None;
    }

    section(ui, "形态", pal, short);
    ui.add(egui::Slider::new(&mut cfg.corner_radius, 0.0..=40.0).text("圆角"));
    ui.add(egui::Slider::new(&mut cfg.shadow, 0.0..=1.0).text("阴影"));
    toggle_row(ui, "阴影随时间移动", &mut cfg.shadow_follow_time, pal, short);
    note(ui, "阴影跟着太阳位置改变方向和长短", pal, short);

    section(ui, "字体", pal, short);
    const PRESETS: [(&str, &str); 7] = [
        ("", "默认（系统组合）"),
        ("C:/Windows/Fonts/simhei.ttf", "黑体"),
        ("C:/Windows/Fonts/Deng.ttf", "等线"),
        ("C:/Windows/Fonts/simkai.ttf", "楷体"),
        ("C:/Windows/Fonts/msyh.ttc", "微软雅黑"),
        ("C:/Windows/Fonts/consola.ttf", "Consolas 等宽"),
        ("C:/Windows/Fonts/georgia.ttf", "Georgia 衬线"),
    ];
    let current = PRESETS
        .iter()
        .find(|(p, _)| *p == cfg.font_path)
        .map(|(_, n)| (*n).to_owned())
        .unwrap_or_else(|| "自定义文件".to_owned());
    egui::ComboBox::from_id_salt("font")
        .selected_text(current)
        .width(ui.available_width() * 0.7)
        .show_ui(ui, |ui| {
            for (path, name) in PRESETS {
                if ui.selectable_label(cfg.font_path == path, name).clicked() {
                    cfg.font_path = path.to_owned();
                }
            }
        });
    ui.horizontal(|ui| {
        if ui.button("浏览字体").clicked() {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("字体", &["ttf", "otf", "ttc"])
                .pick_file()
            {
                cfg.font_path = p.display().to_string();
            }
        }
        if ui.button("恢复默认").clicked() {
            cfg.font_path.clear();
        }
    });
    note(ui, "作用于全部文字，缺字自动回退系统字体", pal, short);
}

fn hotkey_block(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut String,
    idx: usize,
    capturing: &mut Option<usize>,
    pal: Palette,
    short: f32,
) {
    ui.add_space(short * 0.006);
    ui.label(
        egui::RichText::new(name)
            .size(short * 0.018)
            .color(pal.primary),
    );
    ui.horizontal(|ui| {
        if *capturing == Some(idx) {
            ui.label(
                egui::RichText::new("请按下新组合键…")
                    .size(short * 0.017)
                    .color(pal.accent),
            );
            if ui.button("取消").clicked() {
                *capturing = None;
            }
        } else {
            ui.label(
                egui::RichText::new(Combo::parse(value).text())
                    .size(short * 0.017)
                    .monospace()
                    .color(pal.secondary),
            );
            if ui.button("改键").clicked() {
                *capturing = Some(idx);
            }
        }
    });
}

fn page_hotkey(
    ui: &mut egui::Ui,
    cfg: &mut Config,
    capturing: &mut Option<usize>,
    pal: Palette,
    short: f32,
) {
    section(ui, "全局快捷键", pal, short);
    hotkey_block(
        ui,
        "开始 / 暂停番茄钟",
        &mut cfg.hotkey_pomodoro,
        0,
        capturing,
        pal,
        short,
    );
    hotkey_block(
        ui,
        "显示 / 隐藏窗口",
        &mut cfg.hotkey_hide,
        1,
        capturing,
        pal,
        short,
    );
    if ui.button("恢复默认按键").clicked() {
        cfg.hotkey_pomodoro = "ctrl+alt+p".to_owned();
        cfg.hotkey_hide = "ctrl+alt+h".to_owned();
    }

    section(ui, "面板内快捷键", pal, short);
    note(ui, "F1 开关面板 · F2 切换表盘 · F3 番茄钟", pal, short);
    note(ui, "Esc 关闭面板；提醒遮罩在时优先关提醒", pal, short);

    section(ui, "说明", pal, short);
    note(ui, "快捷键由后台监视按键实现，不抢系统热键", pal, short);
    note(ui, "代价是约 0.1 秒延迟", pal, short);
}

fn page_system(ui: &mut egui::Ui, cfg: &mut Config, pal: Palette, short: f32) {
    section(ui, "启动", pal, short);
    let before = cfg.autostart;
    toggle_row(ui, "开机自动启动", &mut cfg.autostart, pal, short);
    if cfg.autostart != before {
        platform::autostart_set(cfg.autostart);
    }
    note(ui, "绿色版唯一会写系统的地方：当前用户启动项", pal, short);

    section(ui, "托盘", pal, short);
    note(ui, "右键托盘图标：切表盘、窗口模式、设置、退出", pal, short);
    note(ui, "退出请在托盘菜单里点「退出」", pal, short);

    section(ui, "文件", pal, short);
    let path = crate::config::exe_dir().join("CClock.toml");
    note(ui, &path.display().to_string(), pal, short);
    if ui.button("打开所在文件夹").clicked() {
        if let Some(dir) = path.parent() {
            let _ = std::process::Command::new("explorer").arg(dir).spawn();
        }
    }

    section(ui, "关于", pal, short);
    note(ui, &format!("版本 {}", env!("CARGO_PKG_VERSION")), pal, short);
    note(ui, "纯 Rust 自绘，不使用 WebView", pal, short);
}
