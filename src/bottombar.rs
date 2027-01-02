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

/// 底部细长条：轮次圆点 + 进度条 + 剩余时间 + 开始/暂停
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

    let mut action = None;

    egui::Area::new(egui::Id::new("cclock_bar"))
        .fixed_pos(pos2(x, y))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
            let p = ui.painter().clone();

            // 条底
            p.rect_filled(rect, h * 0.5, pal.outline);

            // 先登记整条（右键 = 重置），后登记的按钮在它上层，点击不会被抢
            let bar_resp = ui.interact(rect, ui.id().with("bar"), Sense::click());
            if bar_resp.secondary_clicked() {
                action = Some(BarAction::Reset);
            }

            let cy = rect.center().y;
            let font = FontId::new(short * 0.030, FontFamily::Proportional);

            // 左侧轮次圆点
            let dot_r = short * 0.009;
            let dot_step = short * 0.032;
            let n = cfg.pomodoro.long_every.max(1);
            let filled = if pomo.done_focus > 0 && pomo.done_focus % n == 0 {
                n
            } else {
                pomo.done_focus % n
            };
            let mut dx = rect.left() + short * 0.030;
            for i in 0..n {
                let c = if i < filled { pal.accent } else { pal.secondary };
                let _ = if i < filled {
                    p.circle_filled(pos2(dx, cy), dot_r, c)
                } else {
                    p.circle_stroke(pos2(dx, cy), dot_r, Stroke::new(1.2, c))
                };
                dx += dot_step;
            }

            // 右侧按钮
            let btn_w = short * 0.115;
            let btn_h = h * 0.74;
            let btn_rect = Rect::from_center_size(
                pos2(rect.right() - short * 0.030 - btn_w * 0.5, cy),
                vec2(btn_w, btn_h),
            );
            // 剩余时间
            let time_rect = Rect::from_center_size(
                pos2(btn_rect.left() - short * 0.075, cy),
                vec2(short * 0.13, h),
            );

            // 中间进度条
            let bar_left = dx + short * 0.02;
            let bar_right = time_rect.left() - short * 0.03;
            let bar_w = (bar_right - bar_left).max(short * 0.05);
            let bar_h = (short * 0.008).max(2.0);
            let track = Rect::from_center_size(
                pos2(bar_left + bar_w * 0.5, cy),
                vec2(bar_w, bar_h),
            );
            p.rect_filled(track, bar_h * 0.5, pal.bg);
            let fill_w = bar_w * pomo.progress().clamp(0.0, 1.0);
            if fill_w > 0.5 {
                let fill = Rect::from_min_size(track.min, vec2(fill_w, bar_h));
                p.rect_filled(fill, bar_h * 0.5, pal.accent);
            }

            // 剩余时间
            let label = match pomo.state {
                State::Running | State::Paused => {
                    format!("{} {}", pomo.phase.label(), pomodoro::mmss(pomo.remaining()))
                }
                State::Alerting => "已结束".to_owned(),
                State::Idle => format!("{} {}", pomo.phase.label(), pomodoro::mmss(pomo.total())),
            };
            p.text(
                time_rect.center(),
                Align2::CENTER_CENTER,
                label,
                font.clone(),
                pal.primary,
            );

            // 按钮（自绘 + 手动命中）
            let btn_resp = ui.interact(btn_rect, ui.id().with("pp"), Sense::click());
            let hover = btn_resp.hovered();
            let bg = if hover {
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

/// 提醒遮罩（盖在时钟窗口上，只盖副屏）
pub enum AlertAction {
    Next,
    Later,
}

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
    let layer = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::new("cclock_alert_layer"),
    ));
    layer.rect_filled(
        screen,
        egui::CornerRadius::ZERO,
        Color32::from_black_alpha((alpha.clamp(0.0, 0.9) * 255.0) as u8),
    );

    let font_title = FontId::new(short * 0.085, FontFamily::Proportional);
    let font_sub = FontId::new(short * 0.032, FontFamily::Proportional);
    let cy = screen.center().y - short * 0.06;
    layer.text(
        pos2(screen.center().x, cy),
        Align2::CENTER_CENTER,
        title,
        font_title,
        pal.primary,
    );
    layer.text(
        pos2(screen.center().x, cy + short * 0.075),
        Align2::CENTER_CENTER,
        sub,
        font_sub,
        pal.secondary,
    );

    let mut out = None;
    egui::Area::new(egui::Id::new("cclock_alert_btns"))
        .fixed_pos(pos2(screen.center().x - short * 0.30, cy + short * 0.14))
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            let bh = short * 0.07;
            let bw = short * 0.22;
            let font = FontId::new(short * 0.030, FontFamily::Proportional);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(bw, bh), Sense::hover());
                let p = ui.painter().clone();
                let resp = ui.interact(r, ui.id().with("alert_next"), Sense::click());
                let bg = if resp.hovered() {
                    pal.accent.gamma_multiply(1.15)
                } else {
                    pal.accent
                };
                p.rect_filled(r, bh * 0.5, bg);
                p.text(r.center(), Align2::CENTER_CENTER, next_label, font.clone(), pal.bg);
                if resp.clicked() {
                    out = Some(AlertAction::Next);
                }

                ui.add_space(short * 0.04);

                let (r2, _) = ui.allocate_exact_size(vec2(bw * 0.8, bh), Sense::hover());
                let p2 = ui.painter().clone();
                let resp2 = ui.interact(r2, ui.id().with("alert_later"), Sense::click());
                p2.rect_filled(r2, bh * 0.5, pal.outline);
                p2.text(r2.center(), Align2::CENTER_CENTER, "稍后", font, pal.secondary);
                if resp2.clicked() {
                    out = Some(AlertAction::Later);
                }
            });
        });

    let _ = layer;
    out
}
