use super::{date_text, Ctx};
use crate::theme::{self, rel, Palette};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontFamily, FontId, Painter, Rect};
use std::sync::Arc;

/// 两种翻牌动效，对应参考视频 1 和 2。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// 视频 1：短促快翻，一次成型，边缘压扁是线性的。
    Quick,
    /// 视频 2：慢一些，上片落下 + 下片展开，压扁带透视收缩，且分多段明暗。
    Smooth,
}

pub fn mode_of(id: &str) -> Mode {
    if id == "smooth" {
        Mode::Smooth
    } else {
        Mode::Quick
    }
}

pub fn duration(mode: Mode) -> f64 {
    match mode {
        Mode::Quick => 0.26,
        Mode::Smooth => 0.55,
    }
}

/// 时 / 分 / 秒各一张卡，卡里两位数字各自独立翻。
pub struct FlipState {
    digits: [u8; 6],
    prev: [u8; 6],
    start: [Option<f64>; 6],
    t: [f32; 6],
}

fn advance(start: &mut Option<f64>, now_t: f64, dur: f64) -> f32 {
    match start {
        Some(s) => {
            let v = (((now_t - *s) / dur).clamp(0.0, 1.0)) as f32;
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

    pub fn tick(&mut self, h: u32, m: u32, s: u32, now_t: f64, dur: f64) {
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
            self.t[i] = advance(&mut self.start[i], now_t, dur);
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
    let mode = mode_of(&c.cfg.flip_mode);

    // 三张卡：时、分、秒。每张卡里两位数字之间不留缝。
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
            (c.flip.digits[g * 2], c.flip.prev[g * 2], c.flip.t[g * 2]),
            (
                c.flip.digits[g * 2 + 1],
                c.flip.prev[g * 2 + 1],
                c.flip.t[g * 2 + 1],
            ),
        ];
        draw_card(c, card, cells, digits, radius, font_size, &pal, mode);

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

/// 把文字沿铰链线纵向压扁。
/// persp > 1 时做非线性压缩（离铰链越近压得越狠），用来模拟透视。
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
    persp: f32,
    half: f32,
) {
    if scale <= 0.02 {
        return;
    }
    if (scale - 1.0).abs() < 0.002 && persp <= 1.001 {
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
                let dy = v.pos.y - hinge;
                let ad = dy.abs();
                let nd = if persp <= 1.001 || half <= 0.5 {
                    ad * scale
                } else {
                    half * (ad / half).powf(persp) * scale
                };
                v.pos.y = hinge + dy.signum() * nd;
            }
            painter.add(egui::Shape::Mesh(Arc::new(mesh)));
        }
    }
}

/// 一张卡：上下两块板，中缝两侧是直角，只有卡片最外侧四角是圆角。
#[allow(clippy::too_many_arguments)]
fn draw_card(
    c: &Ctx,
    card: Rect,
    cells: [Rect; 2],
    digits: [(u8, u8, f32); 2],
    radius: f32,
    font_size: f32,
    pal: &Palette,
    mode: Mode,
) {
    let p = c.painter;
    let short = c.short;

    let hinge = card.center().y;
    let seam = short * 0.005;
    let top_r = Rect::from_min_max(card.min, pos2(card.right(), hinge - seam));
    let bot_r = Rect::from_min_max(pos2(card.left(), hinge + seam), card.max);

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
            c, card, *cell, digit.0, digit.1, digit.2, hinge, seam, font_size, pal, mode, r,
        );
    }
}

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
    mode: Mode,
    r: u8,
) {
    let p = c.painter;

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
    let top_h = (hinge - seam - card.top()).max(1.0);
    let bot_h = (card.bottom() - hinge - seam).max(1.0);
    let persp = match mode {
        Mode::Quick => 1.0,
        Mode::Smooth => 1.45,
    };

    // 静止：上下两半都画当前数字（上一版这里就漏了，导致下半一直是空的）
    if raw_t >= 1.0 {
        paint_text(
            c.ctx,
            p,
            g_cur.clone(),
            pos_cur,
            pal.primary,
            clip_top,
            hinge - seam,
            1.0,
            1.0,
            top_h,
        );
        paint_text(
            c.ctx,
            p,
            g_cur,
            pos_cur,
            pal.primary,
            clip_bot,
            hinge + seam,
            1.0,
            1.0,
            bot_h,
        );
        return;
    }

    if raw_t < 0.5 {
        // 前半段：上半只有下落的旧片，背后不显示新数字；下半保持旧数字
        let pa = (raw_t / 0.5).clamp(0.0, 1.0);
        paint_text(
            c.ctx,
            p,
            g_prev.clone(),
            pos_prev,
            pal.primary,
            clip_bot,
            hinge + seam,
            1.0,
            1.0,
            bot_h,
        );

        let s = match mode {
            Mode::Quick => (1.0 - pa).powi(2),
            Mode::Smooth => (1.0 - pa).powf(1.5),
        };
        if s > 0.01 {
            let pivot = hinge - seam;
            let outer = pivot - top_h * s;
            let flap = Rect::from_min_max(pos2(cell.left(), outer), pos2(cell.right(), pivot));
            let fr = (r as f32 * s).clamp(0.0, 255.0) as u8;
            p.rect_filled(
                flap,
                egui::CornerRadius {
                    nw: fr,
                    ne: fr,
                    sw: 0,
                    se: 0,
                },
                pal.outline,
            );
            paint_text(
                c.ctx,
                p,
                g_prev,
                pos_prev,
                pal.primary,
                flap,
                pivot,
                s,
                persp,
                top_h,
            );
            shade(p, flap, true, s, mode);
        }
    } else {
        // 后半段：上半新数字一次性出现（不再滑动露出），下半从中缝往下展开
        let pb = ((raw_t - 0.5) / 0.5).clamp(0.0, 1.0);
        paint_text(
            c.ctx,
            p,
            g_cur.clone(),
            pos_cur,
            pal.primary,
            clip_top,
            hinge - seam,
            1.0,
            1.0,
            top_h,
        );

        let s = match mode {
            Mode::Quick => 1.0 - (1.0 - pb).powi(2),
            Mode::Smooth => 1.0 - (1.0 - pb).powf(1.6),
        };
        let pivot = hinge + seam;
        let outer = pivot + bot_h * s;
        let flap = Rect::from_min_max(pos2(cell.left(), pivot), pos2(cell.right(), outer));
        paint_text(
            c.ctx,
            p,
            g_cur,
            pos_cur,
            pal.primary,
            flap,
            pivot,
            s,
            persp,
            bot_h,
        );
        shade(p, flap, false, s, mode);
    }
}

/// 翻动片上的明暗。越靠近中缝越暗，看起来是背光。
/// 模式一叠一层，模式二切成多条横带，更接近视频里的渐变。
fn shade(p: &Painter, flap: Rect, upper: bool, s: f32, mode: Mode) {
    let near_hinge = 1.0 - s;
    match mode {
        Mode::Quick => {
            let a = (20.0 + 105.0 * near_hinge) as u8;
            p.rect_filled(flap, 0.0, Color32::from_black_alpha(a));
        }
        Mode::Smooth => {
            let bands = 7;
            let h = flap.height() / bands as f32;
            for i in 0..bands {
                let t = (i as f32 + 0.5) / bands as f32;
                // t 是从外侧到中缝的比例
                let near = if upper { t } else { 1.0 - t };
                let a = (12.0 + 150.0 * near * (0.35 + 0.65 * near_hinge)) as u8;
                let band = Rect::from_min_size(
                    pos2(flap.left(), flap.top() + i as f32 * h),
                    vec2(flap.width(), h + 0.5),
                );
                p.rect_filled(band, 0.0, Color32::from_black_alpha(a));
            }
        }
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
