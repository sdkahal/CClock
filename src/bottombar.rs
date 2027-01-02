use crate::config::Config;
use crate::pomodoro::{self, Pomodoro, State};
use crate::theme::Palette;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontFamily, FontId, Rect, Sense, Stroke,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BarAction {
    StartPause,
    Reset,
}

/// 底部两个胶囊：左边是轮次圆点，右边是“剩余时间 + 进度条 + 开始/暂停”
pub fn show(
    ctx: &egui::Context,
    cfg: &Config,
    pal: &Palette,
    short: f32,
    pomo: &Pomodoro,
) -> Option<BarAction> {
    let screen = ctx.screen_rect();
    let h = short * 0.075;
    let w = screen.width() - short * 0.10;
    let x = screen.center().x - w * 0.5;
    let y = screen.bottom() - h - short * 0.030;

    // 左侧圆点胶囊宽度跟着轮次数量走
    let n = cfg.pomodoro.long_every.max(1);
    let dot_r = short * 0.009;
    let dot_step = short * 0.030;
    let pad_x = h * 0.55;
    let dots_w = pad_x * 2.0 + dot_step * (n.saturating_sub(1)) as f32;
    let gap = short * 0.018;
    let main_w = (w - dots_w - gap).max(short * 0.30);

    let mut action = None;

    egui::Area::new(egui::Id::new("cclock_bar"))
        .fixed_pos(pos2(x, y))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let (whole, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
            let p = ui.painter().clone();
            let cy = whole.center().y;

            let dots_rect = Rect::from_min_size(whole.min, vec2(dots_w, h));
            let main_rect = Rect::from_min_size(
                pos2(dots_rect.right() + gap, whole.top()),
                vec2(main_w, h),
            );

            // 整条右键 = 重置本轮
            let bar_resp = ui.interact(whole, ui.id().with("bar"), Sense::click());
            if bar_resp.secondary_clicked() {
                action = Some(BarAction::Reset);
            }

            // 两个独立的胶囊底
            p.rect_filled(dots_rect, h * 0.5, pal.outline);
            p.rect_filled(main_rect, h * 0.5, pal.outline);

            // 轮次圆点
            let filled = if pomo.done_focus > 0 && pomo.done_focus % n == 0 {
                n
            } else {
                pomo.done_focus % n
            };
            let mut dx = dots_rect.left() + pad_x;
            for i in 0..n {
                let c = if i < filled { pal.accent } else { pal.secondary };
                if i < filled {
                    p.circle_filled(pos2(dx, cy), dot_r, c);
                } else {
                    p.circle_stroke(pos2(dx, cy), dot_r, Stroke::new(1.2_f32, c));
                }
                dx += dot_step;
            }

            let font = FontId::new(short * 0.030, FontFamily::Proportional);

            // 右侧按钮：四周留白一致
            let pad = h * 0.17;
            let btn_h = h - pad * 2.0;
            let btn_w = h * 1.45;
            let btn_rect = Rect::from_min_size(
                pos2(main_rect.right() - pad - btn_w, main_rect.top() + pad),
                vec2(btn_w, btn_h),
            );

            // 剩余时间：左对齐、宽度实测
            let label = match pomo.state {
                State::Running | State::Paused => {
                    format!("{} {}", pomo.phase.label(), pomodoro::mmss(pomo.remaining()))
                }
                State::Alerting => "已结束".to_owned(),
                State::Idle => match pomo.snooze_left() {
                    Some(d) => format!("稍后 {}", pomodoro::mmss(d)),
                    None => format!(
                        "{} {}",
                        pomo.phase.label(),
                        pomodoro::mmss(pomo.total())
                    ),
                },
            };
            let galley = p.layout_no_wrap(label, font.clone(), pal.primary);
            let text_x = main_rect.left() + h * 0.45;
            let text_w = galley.size().x;
            let text_h = galley.size().y;
            p.galley(pos2(text_x, cy - text_h * 0.5), galley, pal.primary);

            // 进度条：文字右边到按钮左边
            let bar_left = text_x + text_w + h * 0.35;
            let bar_right = btn_rect.left() - h * 0.35;
            let bar_h = (short * 0.008).max(2.0);
            if bar_right - bar_left > short * 0.04 {
                let bar_w = bar_right - bar_left;
                let track = Rect::from_center_size(
                    pos2((bar_left + bar_right) * 0.5, cy),
                    vec2(bar_w, bar_h),
                );
                p.rect_filled(track, bar_h * 0.5, pal.bg);
                let fw = bar_w * pomo.progress().clamp(0.0, 1.0);
                if fw > 0.5 {
                    let fill = Rect::from_min_size(track.min, vec2(fw, bar_h));
                    p.rect_filled(fill, bar_h * 0.5, pal.accent);
                }
            }

            // 按钮
            let btn_resp = ui.interact(btn_rect, ui.id().with("pp"), Sense::click());
            let bg = if btn_resp.hovered() {
                pal.accent.gamma_multiply(1.15)
            } else {
                pal.accent
            };
            p.rect_filled(btn_rect, btn_h * 0.5, bg);
            let text = match pomo.state {
                State::Running => "暂停",
                State::Paused => "继续",
                State::Alerting => "收下",
                State::Idle => "开始",
            };
            p.text(
                btn_rect.center(),
                Align2::CENTER_CENTER,
                text,
                font.clone(),
                pal.bg,
            );
            if btn_resp.clicked() {
                action = Some(BarAction::StartPause);
            }
        });

    action
}

pub enum AlertAction {
    Next,
    /// 稍后几分钟再提醒
    Later,
    /// 直接关掉（点空白处 / Esc），不再提醒
    Dismiss,
}

/// 提醒遮罩：盖在时钟上（只盖副屏），按钮在最上层
pub fn alert(
    ctx: &egui::Context,
    pal: &Palette,
    short: f32,
    title: &str,
    sub: &str,
    next_label: &str,
    alpha: f32,
) -> Option<AlertAction> {
    let screen = ctx.screen_rect();

    // 遮罩画在 Foreground 层；按钮所在的 Area 用 Tooltip 层（更高），所以不会被盖住
    let layer = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("cclock_alert_mask"),
    ));
    layer.rect_filled(
        screen,
        egui::CornerRadius::ZERO,
        Color32::from_black_alpha((alpha.clamp(0.0, 1.0) * 255.0) as u8),
    );

    let font_title = FontId::new(short * 0.085, FontFamily::Proportional);
    let font_sub = FontId::new(short * 0.032, FontFamily::Proportional);
    let cx = screen.center().x;
    let cy = screen.center().y - short * 0.055;

    layer.text(
        pos2(cx, cy),
        Align2::CENTER_CENTER,
        title,
        font_title,
        Color32::WHITE,
    );
    layer.text(
        pos2(cx, cy + short * 0.075),
        Align2::CENTER_CENTER,
        sub,
        font_sub,
        Color32::from_rgb(0xC3, 0xC9, 0xD2),
    );

    // 两个按钮整体水平居中
    let bh = short * 0.075;
    let bw_next = short * 0.21;
    let bw_later = short * 0.185;
    let gap = short * 0.025;
    let total = bw_next + gap + bw_later;
    let left = cx - total * 0.5;
    let top = cy + short * 0.135;

    let mut out = None;

    // 点遮罩空白处也关掉。这一层比按钮低，所以点按钮不会误触
    egui::Area::new(egui::Id::new("cclock_alert_blank"))
        .fixed_pos(screen.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let (_, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            if resp.clicked() {
                out = Some(AlertAction::Dismiss);
            }
        });

    egui::Area::new(egui::Id::new("cclock_alert_btns"))
        .fixed_pos(pos2(left, top))
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            let font = FontId::new(short * 0.032, FontFamily::Proportional);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(bw_next, bh), Sense::hover());
                let p = ui.painter().clone();
                let resp = ui.interact(r, ui.id().with("alert_next"), Sense::click());
                let bg = if resp.hovered() {
                    pal.accent.gamma_multiply(1.15)
                } else {
                    pal.accent
                };
                p.rect_filled(r, bh * 0.5, bg);
                p.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    next_label,
                    font.clone(),
                    Color32::from_rgb(0x0A, 0x0C, 0x10),
                );
                if resp.clicked() {
                    out = Some(AlertAction::Next);
                }

                ui.add_space(gap);

                let (r2, _) = ui.allocate_exact_size(vec2(bw_later, bh), Sense::hover());
                let p2 = ui.painter().clone();
                let resp2 = ui.interact(r2, ui.id().with("alert_later"), Sense::click());
                let fill = if resp2.hovered() {
                    Color32::from_white_alpha(80)
                } else {
                    Color32::from_white_alpha(48)
                };
                p2.rect_filled(r2, bh * 0.5, fill);
                p2.text(
                    r2.center(),
                    Align2::CENTER_CENTER,
                    "稍后 5 分钟",
                    font,
                    Color32::WHITE,
                );
                if resp2.clicked() {
                    out = Some(AlertAction::Later);
                }
            });
        });

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        out = Some(AlertAction::Dismiss);
    }

    let _ = layer;
    out
}
