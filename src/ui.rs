use crate::audio;
use crate::config::{Config, CustomColors};
use crate::hotkey::Combo;
use crate::platform;
use crate::theme::{self, Palette, ThemeKind};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense, Stroke,
};

const NAV: [&str; 5] = ["时钟", "番茄钟", "外观", "快捷键", "系统"];

fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

/// 长路径截断成「头…尾」，避免一行字溢出面板。
fn elide(s: &str, max: usize) -> String {
    let n = s.chars().count();
    if n <= max {
        return s.to_owned();
    }
    let head: String = s.chars().take(max.saturating_sub(14)).collect();
    let tail: String = s.chars().skip(n - 12).collect();
    format!("{head}…{tail}")
}

/// 把主题配色灌进 egui 的标准控件样式。
/// 不这么做的话，下拉框、展开的弹层、滑块、按钮全是 egui 默认的白色，
/// 跟主题完全脱节——这也是「白色控件」的唯一正确解法（逐个改必然漏）。
fn apply_visuals(ctx: &egui::Context, pal: Palette) {
    // 只在主题真的变了才灌一次。每帧都 set_visuals 会不断触发重绘，违背省电目标。
    {
        let cur = ctx.style();
        if cur.visuals.panel_fill == pal.bg
            && cur.visuals.override_text_color == Some(pal.primary)
        {
            return;
        }
    }
    let lum = 0.299 * pal.bg.r() as f32 + 0.587 * pal.bg.g() as f32 + 0.114 * pal.bg.b() as f32;
    let mut v = if lum > 140.0 {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };

    v.panel_fill = pal.bg;
    v.window_fill = pal.bg;
    v.extreme_bg_color = pal.outline;
    v.faint_bg_color = pal.outline.gamma_multiply(0.6);
    v.code_bg_color = pal.outline;
    v.override_text_color = Some(pal.primary);
    v.hyperlink_color = pal.accent;
    v.warn_fg_color = pal.accent;
    v.error_fg_color = pal.accent;
    v.selection.bg_fill = with_alpha(pal.accent, 0.35);
    v.selection.stroke = Stroke::new(1.0_f32, pal.primary);

    let ws = &mut v.widgets;
    ws.noninteractive.bg_fill = pal.outline;
    ws.noninteractive.weak_bg_fill = pal.outline;
    ws.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.outline);
    ws.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.primary);

    ws.inactive.bg_fill = pal.outline;
    ws.inactive.weak_bg_fill = pal.outline;
    ws.inactive.bg_stroke = Stroke::new(1.0_f32, pal.outline.gamma_multiply(1.4));
    ws.inactive.fg_stroke = Stroke::new(1.0_f32, pal.primary);

    ws.hovered.bg_fill = pal.outline.gamma_multiply(1.35);
    ws.hovered.weak_bg_fill = pal.outline.gamma_multiply(1.35);
    ws.hovered.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    ws.hovered.fg_stroke = Stroke::new(1.0_f32, pal.primary);

    ws.active.bg_fill = pal.accent;
    ws.active.weak_bg_fill = pal.accent;
    ws.active.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    ws.active.fg_stroke = Stroke::new(1.0_f32, pal.bg);

    ws.open.bg_fill = pal.outline;
    ws.open.weak_bg_fill = pal.outline;
    ws.open.bg_stroke = Stroke::new(1.0_f32, pal.outline.gamma_multiply(1.4));
    ws.open.fg_stroke = Stroke::new(1.0_f32, pal.primary);

    ctx.set_visuals(v);
}

/// 分组小标题：字小、字淡、留白大。首屏顶部不再多一段空白。
fn section(ui: &mut egui::Ui, title: &str, pal: Palette, short: f32) {
    if ui.next_widget_position().y > ui.max_rect().top() + short * 0.014 {
        ui.add_space(short * 0.020);
    }
    ui.label(
        egui::RichText::new(title)
            .size(short * 0.017)
            .color(pal.secondary.gamma_multiply(0.62)),
    );
    ui.add_space(short * 0.006);
}

fn note(ui: &mut egui::Ui, text: &str, pal: Palette, short: f32) {
    ui.label(
        egui::RichText::new(text)
            .size(short * 0.017)
            .color(pal.secondary.gamma_multiply(0.70)),
    );
}

/// 自绘胶囊开关：替代 egui 原生小方框。
/// 圆球颜色跟着主题走——写死白色的话，浅色主题下压在浅色轨道上会看不见。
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
    let knob = if *value { pal.bg } else { pal.secondary };
    p.circle_filled(pos2(knob_x, track.center().y), th * 0.40, knob);

    if resp.clicked() {
        *value = !*value;
    }
}

/// 一排卡片式单选（表盘、翻页方式用）。选中的卡片带强调色描边。
fn choice_cards(
    ui: &mut egui::Ui,
    options: &[(&str, &str)],
    current: &str,
    pal: Palette,
    short: f32,
    per_row: usize,
) -> Option<String> {
    let n = per_row.max(1);
    let gap = short * 0.012;
    let card_w = (ui.available_width() - gap * (n as f32 - 1.0)) / n as f32;
    let card_h = short * 0.052;
    let mut picked = None;
    for chunk in options.chunks(n) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (id, label) in chunk {
                let (rect, resp) = ui.allocate_exact_size(vec2(card_w, card_h), Sense::click());
                let sel = current == *id;
                let p = ui.painter().clone();
                let fill = if sel {
                    with_alpha(pal.accent, 0.18)
                } else if resp.hovered() {
                    with_alpha(pal.primary, 0.08)
                } else {
                    pal.outline
                };
                if sel {
                    // 选中描边用两层矩形实现：外圈强调色，内圈盖回填充色
                    p.rect_filled(rect, 9.0, pal.accent);
                    p.rect_filled(rect.shrink(1.2), 8.0, fill);
                } else {
                    p.rect_filled(rect, 9.0, fill);
                }
                p.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    *label,
                    theme::cjk_font(short * 0.019),
                    if sel { pal.primary } else { pal.secondary },
                );
                if resp.clicked() {
                    picked = Some((*id).to_owned());
                }
            }
        });
    }
    picked
}

/// 主题色板：每张卡片直接用那套主题自己的底色和主字色，
/// 所以无论当前是什么主题，都能看清“选中它会变成什么样子”。
fn theme_cards(ui: &mut egui::Ui, cfg: &mut Config, pal: Palette, short: f32) {
    let gap = short * 0.014;
    let card_w = (ui.available_width() - gap) * 0.5;
    let card_h = short * 0.062;
    for chunk in ThemeKind::ALL.chunks(2) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for k in chunk {
                let (rect, resp) = ui.allocate_exact_size(vec2(card_w, card_h), Sense::click());
                let kp = k.palette();
                let sel = cfg.theme == k.id();
                let p = ui.painter().clone();
                let surface = if resp.hovered() {
                    kp.outline.gamma_multiply(1.25)
                } else {
                    kp.bg
                };
                if sel {
                    p.rect_filled(rect, 10.0, pal.accent);
                    p.rect_filled(rect.shrink(1.4), 9.0, surface);
                } else {
                    p.rect_filled(rect, 10.0, surface);
                }
                p.circle_filled(
                    pos2(rect.left() + card_h * 0.34, rect.center().y),
                    card_h * 0.22,
                    kp.accent,
                );
                p.text(
                    pos2(rect.left() + card_h * 0.64, rect.center().y),
                    Align2::LEFT_CENTER,
                    k.label(),
                    theme::cjk_font(short * 0.018),
                    kp.primary,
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
                with_alpha(pal.accent, 0.35)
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

/// 滑块：标签占一行、滑块占满下一行。
/// 原来标签和滑块挤在同一行，7 寸屏内容区只有约 250 px，必然错位。
fn slider_row<T: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    pal: Palette,
    short: f32,
) {
    ui.add_space(short * 0.004);
    ui.label(
        egui::RichText::new(label)
            .size(short * 0.018)
            .color(pal.primary),
    );
    ui.spacing_mut().slider_width = (ui.available_width() - short * 0.080).max(70.0);
    ui.add(egui::Slider::new(value, range));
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

    // 标准控件（下拉、弹层、滑块、按钮）也跟着主题走
    apply_visuals(ctx, pal);

    // 暗底和面板放在同一个图层里：先铺暗底、再画面板，
    // 这样面板永远在暗底之上，不依赖图层排序。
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
            // 顶部一道极淡高光（纯装饰）。左侧竖线已按要求去掉。
            p.rect_filled(
                Rect::from_min_size(panel.min, vec2(panel.width(), 1.5)),
                CornerRadius::ZERO,
                Color32::from_white_alpha(16),
            );

            // 先吃掉整屏点击：暗底不接收点击的话，点击会穿透到下面的番茄钟条
            let _ = ui.interact(screen, ui.id().with("scrim_swallow"), Sense::click());

            // 头部：小字大字距的英文点缀 + 中文小标题 + 自绘关闭叉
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
                p.circle_filled(
                    close_rect.center(),
                    short * 0.022,
                    with_alpha(pal.primary, 0.10),
                );
            }
            let cc = if close.hovered() {
                pal.primary
            } else {
                pal.secondary
            };
            // 画两条交叉线而不是字形「×」：字形在字框里偏上偏右，几何上无法居中
            let arm = short * 0.0075;
            let cen = close_rect.center();
            let st = Stroke::new(1.5_f32, cc);
            p.line_segment(
                [pos2(cen.x - arm, cen.y - arm), pos2(cen.x + arm, cen.y + arm)],
                st,
            );
            p.line_segment(
                [pos2(cen.x + arm, cen.y - arm), pos2(cen.x - arm, cen.y + arm)],
                st,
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

            let body = Rect::from_min_max(pos2(panel.left(), panel.top() + head_h), panel.max);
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
    if let Some(id) = choice_cards(
        ui,
        &[("digital", "数字"), ("analog", "指针"), ("flip", "翻页")],
        &cfg.dial,
        pal,
        short,
        3,
    ) {
        cfg.dial = id;
    }
    if cfg.dial == "flip" {
        ui.add_space(short * 0.010);
        ui.label(
            egui::RichText::new("翻页方式")
                .size(short * 0.017)
                .color(pal.secondary.gamma_multiply(0.62)),
        );
        if let Some(id) = choice_cards(
            ui,
            &[("digit", "单个数字翻"), ("group", "两位一起翻")],
            &cfg.flip_grain,
            pal,
            short,
            2,
        ) {
            cfg.flip_grain = id;
        }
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
        let (rect, resp) =
            ui.allocate_exact_size(vec2(ui.available_width(), short * 0.038), Sense::click());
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
    {
        let p = &mut cfg.pomodoro;
        slider_row(ui, "专注（分钟）", &mut p.focus_min, 1..=120u32, pal, short);
        slider_row(ui, "短休息（分钟）", &mut p.short_break_min, 1..=30u32, pal, short);
        slider_row(ui, "长休息（分钟）", &mut p.long_break_min, 1..=60u32, pal, short);
        slider_row(ui, "几个专注后长休息", &mut p.long_every, 1..=10u32, pal, short);
    }

    section(ui, "提示音", pal, short);
    let shown = if cfg.sound.is_empty() {
        "内置：三声清铃".to_owned()
    } else {
        elide(&cfg.sound, 40)
    };
    note(ui, &shown, pal, short);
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
    slider_row(ui, "遮罩闪烁（秒）", &mut cfg.flash_secs, 0.0..=15.0f32, pal, short);
    note(ui, "闪完停在纯黑遮罩上等你点", pal, short);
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
    slider_row(ui, "圆角（基准像素）", &mut cfg.corner_radius, 0.0..=40.0f32, pal, short);
    slider_row(ui, "阴影强度", &mut cfg.shadow, 0.0..=1.0f32, pal, short);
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
        .unwrap_or_else(|| {
            if cfg.font_path.is_empty() {
                "默认（系统组合）".to_owned()
            } else {
                elide(&cfg.font_path, 30)
            }
        });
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
                    .color(pal.primary),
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
    note(ui, &elide(&path.display().to_string(), 44), pal, short);
    if ui.button("打开所在文件夹").clicked() {
        if let Some(dir) = path.parent() {
            let _ = std::process::Command::new("explorer").arg(dir).spawn();
        }
    }

    section(ui, "关于", pal, short);
    note(ui, &format!("版本 {}", env!("CARGO_PKG_VERSION")), pal, short);
    note(ui, "纯 Rust 自绘，不使用 WebView", pal, short);
}