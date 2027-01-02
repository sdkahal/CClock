use super::{date_text, Ctx};
use crate::theme::{self, rel, Palette};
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

    // 三张卡：时、分、秒。每张卡里放两位数字，这两位之间不留缝。
    let card_h = short * 0.400;
    let card_w = short * 0.319;
    let cell_w = card_w * 0.5;
    let group_gap = short * 0.100;
    let radius = (c.cfg.corner_radius * scale).max(0.0);
    let font_size = card_h * 0.60;

    let total = card_w * 3.0 + group_gap * 2.0;
    let cy = c.rect.center().y - short * 0.045;

    let mut colons: [f32; 2] = [0.0; 2];
    let mut x = c.rect.center().x - total * 0.5;

    for g in 0..3usize {
        let card = Rect::from_min_size(pos2(x, cy - card_h * 0.5), vec2(card_w, card_h));
        let cells = [
            Rect::from_min_size(card.min, vec2(cell_w, card_h)),
            Rect::from_min_size(pos2(card.left() + cell_w, card.top()), vec2(cell_w, card_h)),
        ];
        let digits = [
            (
                c.flip.digits[g * 2],
                c.flip.prev[g * 2],
                c.flip.t[g * 2],
            ),
            (
                c.flip.digits[g * 2 + 1],
                c.flip.prev[g * 2 + 1],
                c.flip.t[g * 2 + 1],
            ),
        ];
        draw_card(c, card, cells, digits, radius, font_size, &pal);

        x += card_w;
        if g < 2 {
            colons[g] = x + group_gap * 0.5;
            x += group_gap;
        }
    }

    // 两个冒号
    let dot = short * 0.011;
    for cx in colons {
        p.circle_filled(pos2(cx, cy - card_h * 0.14), dot, pal.accent);
        p.circle_filled(pos2(cx, cy + card_h * 0.14), dot, pal.accent);
    }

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

/// 一张卡：上半板 + 下半板，中间一道中缝；里面两位数字各自独立翻。
fn draw_card(
    c: &Ctx,
    card: Rect,
    cells: [Rect; 2],
    digits: [(u8, u8, f32); 2],
    radius: f32,
    font_size: f32,
    pal: &Palette,
) {
    let p = c.painter;
    let short = c.short;

    let hinge = card.center().y;
    // 上下两块板之间的中缝（约 8 像素，按短边比例缩放）
    let seam = short * 0.005;
    let top_r = Rect::from_min_max(card.min, pos2(card.right(), hinge - seam));
    let bot_r = Rect::from_min_max(pos2(card.left(), hinge + seam), card.max);

    // 圆角只留在卡片最外侧的四个角；中缝两侧是直角
    let r = radius.clamp(0.0, 255.0) as u8;
    draw_shadow(p, card, radius, c.cfg.shadow, short);
    p.rect_filled(
        top_r,
        egui::CornerRadius {
            nw: r,
            ne: r,
            sw: 0,
            se: 0,
        },
        pal.outline,
    );
    p.rect_filled(
        bot_r,
        egui::CornerRadius {
            nw: 0,
            ne: 0,
            sw: r,
            se: r,
        },
        pal.outline,
    );

    for (cell, digit) in cells.iter().zip(digits.iter()) {
        draw_digit(
            c, card, *cell, digit.0, digit.1, digit.2, hinge, seam, font_size, pal,
        );
    }
}

/// 单个数字：只在这位数字自己的格子里翻动。
#[allow(clippy::too_many_arguments)]
fn draw_digit(
    c: &Ctx,
    card: Rect,
    cell: Rect,
    cur: u8,
    prev: u8,
    raw_t: f32,
    hinge: f32,
    seam: f32,
    font_size: f32,
    pal: &Palette,
) {
    let p = c.painter;

    // 缓出：开头快、结尾慢
    let t = if raw_t < 1.0 {
        1.0 - (1.0 - raw_t) * (1.0 - raw_t)
    } else {
        1.0
    };

    let font = FontId::new(font_size, FontFamily::Proportional);
    let g_cur = p.layout_no_wrap(cur.to_string(), font.clone(), pal.primary);
    let g_prev = p.layout_no_wrap(prev.to_string(), font, pal.primary);
    let pos_cur = pos2(
        cell.center().x - g_cur.size().x * 0.5,
        card.center().y - g_cur.size().y * 0.5,
    );
    let pos_prev = pos2(
        cell.center().x - g_prev.size().x * 0.5,
        card.center().y - g_prev.size().y * 0.5,
    );

    let clip_top = Rect::from_min_max(
        pos2(cell.left(), card.top()),
        pos2(cell.right(), hinge - seam),
    );
    let clip_bot = Rect::from_min_max(
        pos2(cell.left(), hinge + seam),
        pos2(cell.right(), card.bottom()),
    );

    let animating = raw_t < 1.0;

    // 上半板：新数字
    paint_text(
        c.ctx,
        p,
        g_cur.clone(),
        pos_cur,
        pal.primary,
        clip_top,
        hinge - seam,
        1.0,
    );

    // 下半板：前半段还是旧数字，后半段换新
    if animating && raw_t < 0.5 {
        paint_text(
            c.ctx,
            p,
            g_prev.clone(),
            pos_prev,
            pal.primary,
            clip_bot,
            hinge + seam,
            1.0,
        );
    } else {
        paint_text(
            c.ctx,
            p,
            g_cur.clone(),
            pos_cur,
            pal.primary,
            clip_bot,
            hinge + seam,
            1.0,
        );
    }

    if animating {
        let (s, clip, galley, gpos, pivot, flap) = if t < 0.5 {
            let s = 1.0 - t / 0.5;
            let pivot = hinge - seam;
            let flap = Rect::from_min_max(
                pos2(cell.left(), pivot - (pivot - card.top()) * s),
                pos2(cell.right(), pivot),
            );
            (s, clip_top, g_prev, pos_prev, pivot, flap)
        } else {
            let s = (t - 0.5) / 0.5;
            let pivot = hinge + seam;
            let flap = Rect::from_min_max(
                pos2(cell.left(), pivot),
                pos2(cell.right(), pivot + (card.bottom() - pivot) * s),
            );
            (s, clip_bot, g_cur, pos_cur, pivot, flap)
        };

        paint_text(c.ctx, p, galley, gpos, pal.primary, clip, pivot, s);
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
