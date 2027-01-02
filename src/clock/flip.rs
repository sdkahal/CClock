use super::{date_text, Ctx};
use crate::theme::{self, rel, Palette};
use chrono::Timelike;
use eframe::egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Rect, Stroke,
};

const FLIP_SECS: f64 = 0.25;

/// 翻页钟的运行时状态：记住当前值、上一个值、动画进度。
#[derive(Default)]
pub struct FlipState {
    cur_h: u32,
    cur_m: u32,
    prev_h: u32,
    prev_m: u32,
    start: Option<f64>,
    t: f32,
}

impl FlipState {
    pub fn new() -> Self {
        Self {
            t: 1.0,
            ..Default::default()
        }
    }

    /// 每帧调用：时间一变就记下旧值并启动 250ms 动画。
    pub fn tick(&mut self, h: u32, m: u32, now_t: f64) {
        if self.cur_h != h || self.cur_m != m {
            self.prev_h = self.cur_h;
            self.prev_m = self.cur_m;
            self.cur_h = h;
            self.cur_m = m;
            self.start = Some(now_t);
        }
        self.t = match self.start {
            Some(s) => {
                let v = ((now_t - s) as f32 / FLIP_SECS as f32).clamp(0.0, 1.0);
                if v >= 1.0 {
                    self.start = None;
                }
                v
            }
            None => 1.0,
        };
    }

    pub fn animating(&self) -> bool {
        self.start.is_some()
    }
}

pub fn draw(c: &Ctx) {
    let p = c.painter;
    let pal = c.pal;
    let short = c.short;
    let scale = theme::scale(short);

    let card_w = short * 0.33;
    let card_h = short * 0.40;
    let gap = short * 0.06;
    let total = card_w * 2.0 + gap;
    let cx = c.rect.center().x;
    let cy = c.rect.center().y - short * 0.045;
    let left = cx - total * 0.5;
    let radius = (c.cfg.corner_radius * scale).max(0.0);
    let font_size = card_h * 0.66;

    let hour_rect = Rect::from_min_size(pos2(left, cy - card_h * 0.5), vec2(card_w, card_h));
    let min_rect = Rect::from_min_size(
        pos2(left + card_w + gap, cy - card_h * 0.5),
        vec2(card_w, card_h),
    );

    let hour_now = format!("{:02}", c.flip.cur_h);
    let hour_prev = format!("{:02}", c.flip.prev_h);
    let min_now = format!("{:02}", c.flip.cur_m);
    let min_prev = format!("{:02}", c.flip.prev_m);

    draw_card(p, hour_rect, &hour_now, &hour_prev, c, radius, font_size, &pal);
    draw_card(p, min_rect, &min_now, &min_prev, c, radius, font_size, &pal);

    // 中间的冒号
    let dot = short * 0.011;
    let colon_x = left + card_w + gap * 0.5;
    p.circle_filled(pos2(colon_x, cy - card_h * 0.14), dot, pal.accent);
    p.circle_filled(pos2(colon_x, cy + card_h * 0.14), dot, pal.accent);

    // 秒：放在右侧卡片（分钟）的右下角
    if c.cfg.show_seconds {
        let pad = short * 0.024;
        let font_sec = FontId::new(short * 0.042, FontFamily::Proportional);
        p.text(
            pos2(min_rect.right() - pad, min_rect.bottom() - pad),
            Align2::RIGHT_BOTTOM,
            format!("{:02}", c.now.second()),
            font_sec,
            pal.secondary,
        );
    }
    let below = cy + card_h * 0.5 + short * 0.075;
    if c.cfg.show_date {
        p.text(
            pos2(cx, below),
            Align2::CENTER_CENTER,
            date_text(&c.now),
            theme::cjk_font(short * rel::DATE),
            pal.secondary,
        );
    }
}

fn draw_card(
    p: &Painter,
    rect: Rect,
    cur: &str,
    prev: &str,
    c: &Ctx,
    radius: f32,
    font_size: f32,
    pal: &Palette,
) {
    let short = c.short;
    let t = c.flip.t;
    let mid = rect.center().y;

    // 阴影：叠几层逐渐变大、变淡的圆角矩形，模拟柔化边缘
    draw_shadow(p, rect, radius, c.cfg.shadow, short);

    // 卡身
    p.rect_filled(rect, radius, pal.outline);

    // 新数字：上下两半已经是新值
    let font = FontId::new(font_size, FontFamily::Proportional);
    p.text(rect.center(), Align2::CENTER_CENTER, cur, font, pal.primary);

    // 假 3D：上半卡带着旧数字，向中缝压扁并变暗
    if t < 1.0 {
        let s = 1.0 - t;
        let flap_h = rect.height() * 0.5 * s;
        let flap = Rect::from_min_max(pos2(rect.left(), mid - flap_h), pos2(rect.right(), mid));
        let fp = p.with_clip_rect(flap);
        let ffont = FontId::new((font_size * s).max(1.0), FontFamily::Proportional);
        fp.text(
            pos2(rect.center().x, mid - flap_h * 0.5),
            Align2::CENTER_CENTER,
            prev,
            ffont,
            pal.primary,
        );
        let a = ((t * 120.0 * c.cfg.shadow.max(0.15)) as u8).min(160);
        fp.rect_filled(flap, CornerRadius::ZERO, Color32::from_black_alpha(a));
    }

    // 中缝
    let w = (short * 0.0035).max(1.0);
    p.line_segment(
        [
            pos2(rect.left() + short * 0.004, mid),
            pos2(rect.right() - short * 0.004, mid),
        ],
        Stroke::new(w, pal.bg),
    );
}

/// 卡片投影。午夜黑这类深色背景下，蓝白阴影比黑阴影明显，所以这里直接加暗。
fn draw_shadow(p: &Painter, rect: Rect, radius: f32, strength: f32, short: f32) {
    if strength <= 0.001 {
        return;
    }
    let spread = short * 0.035 * strength;
    let steps = 8;
    for i in (0..steps).rev() {
        let g = spread * (i as f32 + 1.0) / steps as f32;
        // 每层固定很淡，重叠向内自然累积成渐变，不会形成硬黑边
        let alpha = (18.0 * strength).min(40.0) as u8;
        let r = rect.translate(vec2(0.0, g * 0.6)).expand(g);
        p.rect_filled(r, radius + g, Color32::from_black_alpha(alpha));
    }
}
