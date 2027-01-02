use super::{date_text, Ctx};
use crate::theme::{self, rel, Palette};
use chrono::Timelike;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontFamily, FontId, Painter, Rect,
};
use std::sync::Arc;

const FLIP_SECS: f64 = 0.45;

/// 六个独立数字卡：时十/时个/分十/分个/秒十/秒个。
/// 每位自己一套动画，所以只有真的变了的那位才翻。
pub struct FlipState {
    digits: [u8; 6],
    prev: [u8; 6],
    start: [Option<f64>; 6],
    t: [f32; 6],
}

fn advance(start: &mut Option<f64>, now_t: f64) -> f32 {
    match start {
        Some(s) => {
            let v = ((now_t - *s) as f32 / FLIP_SECS as f32).clamp(0.0, 1.0);
            if v >= 1.0 {
                *start = None;
            }
            v
        }
        None => 1.0,
    }
}

impl FlipState {
    pub fn new() -> Self {
        Self {
            digits: [0; 6],
            prev: [0; 6],
            start: [None; 6],
            t: [1.0; 6],
        }
    }

    pub fn tick(&mut self, h: u32, m: u32, s: u32, now_t: f64) {
        let want = [
            ((h / 10) % 10) as u8,
            (h % 10) as u8,
            (m / 10) as u8,
            (m % 10) as u8,
            (s / 10) as u8,
            (s % 10) as u8,
        ];
        for i in 0..6 {
            if self.digits[i] != want[i] {
                self.prev[i] = self.digits[i];
                self.digits[i] = want[i];
                self.start[i] = Some(now_t);
            }
            self.t[i] = advance(&mut self.start[i], now_t);
        }
    }

    pub fn animating(&self) -> bool {
        self.start.iter().any(|s| s.is_some())
    }
}

pub fn draw(c: &Ctx) {
    let p = c.painter;
    let pal = c.pal;
    let short = c.short;
    let scale = theme::scale(short);

    let card_w = short * 0.175;
    let card_h = short * 0.400;
    let sec_w = short * 0.115;
    let sec_h = short * 0.280;
    let pair_gap = short * 0.022;
    let group_gap = short * 0.055;
    let radius = (c.cfg.corner_radius * scale).max(0.0);

    let group_w = card_w * 2.0 + pair_gap;
    let sec_group_w = sec_w * 2.0 + pair_gap * 0.75;
    let total = group_w * 2.0 + group_gap * 2.0 + sec_group_w;

    let cy = c.rect.center().y - short * 0.045;
    let mut x = c.rect.center().x - total * 0.5;

    // 时
    let mut rects: [Rect; 6] = [Rect::NOTHING; 6];
    let hour_left = x;
    rects[0] = Rect::from_min_size(pos2(x, cy - card_h * 0.5), vec2(card_w, card_h));
    x += card_w + pair_gap;
    rects[1] = Rect::from_min_size(pos2(x, cy - card_h * 0.5), vec2(card_w, card_h));
    x += card_w + group_gap;

    // 分
    rects[2] = Rect::from_min_size(pos2(x, cy - card_h * 0.5), vec2(card_w, card_h));
    x += card_w + pair_gap;
    rects[3] = Rect::from_min_size(pos2(x, cy - card_h * 0.5), vec2(card_w, card_h));
    x += card_w + group_gap;

    // 秒
    rects[4] = Rect::from_min_size(pos2(x, cy - sec_h * 0.5), vec2(sec_w, sec_h));
    x += sec_w + pair_gap * 0.75;
    rects[5] = Rect::from_min_size(pos2(x, cy - sec_h * 0.5), vec2(sec_w, sec_h));

    for i in 0..6 {
        let font_size = (if i >= 4 { sec_h } else { card_h }) * 0.66;
        draw_card(
            c,
            rects[i],
            c.flip.digits[i],
            c.flip.prev[i],
            c.flip.t[i],
            radius,
            font_size,
            &pal,
        );
    }

    // 两个冒号
    let dot = short * 0.011;
    let after_hour = hour_left + group_w + group_gap * 0.5;
    p.circle_filled(pos2(after_hour, cy - card_h * 0.14), dot, pal.accent);
    p.circle_filled(pos2(after_hour, cy + card_h * 0.14), dot, pal.accent);
    let after_min = after_hour + group_gap * 0.5 + group_w + group_gap * 0.5;
    p.circle_filled(pos2(after_min, cy - card_h * 0.12), dot * 0.85, pal.accent);
    p.circle_filled(pos2(after_min, cy + card_h * 0.12), dot * 0.85, pal.accent);

    let below = cy + card_h * 0.5 + short * 0.075;
    if c.cfg.show_date {
        p.text(
            pos2(c.rect.center().x, below),
            Align2::CENTER_CENTER,
            date_text(&c.now),
            theme::cjk_font(short * rel::DATE),
            pal.secondary,
        );
    }
}

/// 把一段文字以“沿铰链线纵向压缩”的方式画出来。
#[allow(clippy::too_many_arguments)]
fn paint_text(
    ctx: &egui::Context,
    painter: &Painter,
    galley: Arc<egui::Galley>,
    pos: egui::Pos2,
    color: Color32,
    clip: Rect,
    hinge: f32,
    scale: f32,
) {
    if scale <= 0.02 {
        return;
    }
    if (scale - 1.0).abs() < 0.002 {
        painter.with_clip_rect(clip).galley(pos, galley, color);
        return;
    }

    let shape = egui::epaint::TextShape::new(pos, galley, color);
    let clipped = egui::epaint::ClippedShape {
        clip_rect: clip,
        shape: egui::Shape::Text(shape),
    };
    let prims = ctx.tessellate(vec![clipped], ctx.pixels_per_point());
    for prim in prims {
        if let egui::epaint::Primitive::Mesh(mut mesh) = prim.primitive {
            for v in &mut mesh.vertices {
                v.pos.y = hinge + (v.pos.y - hinge) * scale;
            }
            painter.add(egui::Shape::Mesh(Arc::new(mesh)));
        }
    }
}

fn draw_card(
    c: &Ctx,
    rect: Rect,
    cur: u8,
    prev: u8,
    raw_t: f32,
    radius: f32,
    font_size: f32,
    pal: &Palette,
) {
    let p = c.painter;
    let short = c.short;

    // 缓出：开头快、结尾慢
    let t = if raw_t < 1.0 {
        1.0 - (1.0 - raw_t) * (1.0 - raw_t)
    } else {
        1.0
    };

    let hinge = rect.center().y;
    // 上下两半分开画，中间留一道缝
    let seam = (short * 0.007).max(2.0) * 0.5;
    let top_r = Rect::from_min_max(rect.min, pos2(rect.right(), hinge - seam));
    let bot_r = Rect::from_min_max(pos2(rect.left(), hinge + seam), rect.max);

    draw_shadow(p, rect, radius, c.cfg.shadow, short);
    p.rect_filled(top_r, radius, pal.outline);
    p.rect_filled(bot_r, radius, pal.outline);

    let font = FontId::new(font_size, FontFamily::Proportional);
    let cur_s = cur.to_string();
    let prev_s = prev.to_string();
    let g_cur = p.layout_no_wrap(cur_s, font.clone(), pal.primary);
    let g_prev = p.layout_no_wrap(prev_s, font.clone(), pal.primary);
    let pos_cur = pos2(
        rect.center().x - g_cur.size().x * 0.5,
        rect.center().y - g_cur.size().y * 0.5,
    );
    let pos_prev = pos2(
        rect.center().x - g_prev.size().x * 0.5,
        rect.center().y - g_prev.size().y * 0.5,
    );

    let animating = raw_t < 1.0;

    // 上半：新数字
    paint_text(
        c.ctx, p, g_cur.clone(), pos_cur, pal.primary, top_r, hinge, 1.0,
    );

    // 下半：前半段旧数字，后半段新数字
    if animating && raw_t < 0.5 {
        paint_text(
            c.ctx, p, g_prev.clone(), pos_prev, pal.primary, bot_r, hinge, 1.0,
        );
    } else {
        paint_text(
            c.ctx, p, g_cur.clone(), pos_cur, pal.primary, bot_r, hinge, 1.0,
        );
    }

    // 翻动中的卡
    if animating {
        let (s, clip, galley, gpos, flap) = if t < 0.5 {
            let s = 1.0 - t / 0.5;
            let flap = Rect::from_min_max(
                pos2(rect.left(), hinge - seam - (hinge - seam - top_r.top()) * s),
                pos2(rect.right(), hinge - seam),
            );
            (s, top_r, g_prev.clone(), pos_prev, flap)
        } else {
            let s = (t - 0.5) / 0.5;
            let flap = Rect::from_min_max(
                pos2(rect.left(), hinge + seam),
                pos2(rect.right(), hinge + seam + (bot_r.bottom() - hinge - seam) * s),
            );
            (s, bot_r, g_cur.clone(), pos_cur, flap)
        };

        paint_text(c.ctx, p, galley, gpos, pal.primary, clip, hinge, s);
        let a = (25.0 + 95.0 * (1.0 - s)) as u8;
        p.rect_filled(flap, 0.0, Color32::from_black_alpha(a));
    }
}

/// 卡片投影。
fn draw_shadow(p: &Painter, rect: Rect, radius: f32, strength: f32, short: f32) {
    if strength <= 0.001 {
        return;
    }
    let spread = short * 0.035 * strength;
    let steps = 8;
    for i in (0..steps).rev() {
        let g = spread * (i as f32 + 1.0) / steps as f32;
        let alpha = (18.0 * strength).min(40.0) as u8;
        let r = rect.translate(vec2(0.0, g * 0.6)).expand(g);
        p.rect_filled(r, radius + g, Color32::from_black_alpha(alpha));
    }
}
