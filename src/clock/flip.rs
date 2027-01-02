use super::{date_text, Ctx};
use crate::theme::{self, rel, Palette};
use chrono::Timelike;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontFamily, FontId, Painter, Rect, Stroke,
};
use std::sync::Arc;

const FLIP_SECS: f64 = 0.45;

/// 翻页钟的运行时状态：记住当前值、上一个值、动画进度。
#[derive(Default)]
pub struct FlipState {
    cur_h: u32,
    cur_m: u32,
    prev_h: u32,
    prev_m: u32,
    /// 时、分各自一套动画（分钟变时，小时不动）
    start_h: Option<f64>,
    start_m: Option<f64>,
    t_h: f32,
    t_m: f32,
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
            t_h: 1.0,
            t_m: 1.0,
            ..Default::default()
        }
    }

    pub fn tick(&mut self, h: u32, m: u32, now_t: f64) {
        if self.cur_m != m {
            self.prev_m = self.cur_m;
            self.cur_m = m;
            self.start_m = Some(now_t);
        }
        if self.cur_h != h {
            self.prev_h = self.cur_h;
            self.cur_h = h;
            self.start_h = Some(now_t);
        }
        self.t_m = advance(&mut self.start_m, now_t);
        self.t_h = advance(&mut self.start_h, now_t);
    }

    pub fn animating(&self) -> bool {
        self.start_h.is_some() || self.start_m.is_some()
    }
}

pub fn draw(c: &Ctx) {
    let p = c.painter;
    let pal = c.pal;
    let short = c.short;
    let scale = theme::scale(short);

    let card_w = short * 0.385;
    let card_h = short * 0.40;
    let gap = short * 0.05;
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

    draw_card(
        c, hour_rect, &hour_now, &hour_prev, radius, font_size, &pal, c.flip.t_h,
    );
    draw_card(
        c, min_rect, &min_now, &min_prev, radius, font_size, &pal, c.flip.t_m,
    );

    // 中间的冒号
    let dot = short * 0.011;
    let colon_x = left + card_w + gap * 0.5;
    p.circle_filled(pos2(colon_x, cy - card_h * 0.14), dot, pal.accent);
    p.circle_filled(pos2(colon_x, cy + card_h * 0.14), dot, pal.accent);

    // 秒：放在分钟卡片右下角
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

/// 把一段文字以“沿铰链线纵向压缩”的方式画出来。
/// 做法：先让 egui 把字形转成三角形网格，再把顶点 Y 往铰链线拉近——
/// 这比逐帧重新排版不同字号的文字快很多，而且笔画是真正的压扁而不是“又小一号”。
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
    cur: &str,
    prev: &str,
    radius: f32,
    font_size: f32,
    pal: &Palette,
    raw_t: f32,
) {
    let p = c.painter;
    let short = c.short;
    // 缓出：开头快、结尾慢，看起来像被重力撑着落下来
    let raw = raw_t;
    let t = if raw < 1.0 {
        1.0 - (1.0 - raw) * (1.0 - raw)
    } else {
        1.0
    };

    // 阴影 + 卡身
    draw_shadow(p, rect, radius, c.cfg.shadow, short);
    p.rect_filled(rect, radius, pal.outline);

    let hinge = rect.center().y;
    let top_half = Rect::from_min_max(rect.min, pos2(rect.right(), hinge));
    let bot_half = Rect::from_min_max(pos2(rect.left(), hinge), rect.max);

    let font = FontId::new(font_size, FontFamily::Proportional);
    let g_cur = p.layout_no_wrap(cur.to_owned(), font.clone(), pal.primary);
    let g_prev = p.layout_no_wrap(prev.to_owned(), font.clone(), pal.primary);
    let pos_cur = pos2(
        rect.center().x - g_cur.size().x * 0.5,
        rect.center().y - g_cur.size().y * 0.5,
    );
    let pos_prev = pos2(
        rect.center().x - g_prev.size().x * 0.5,
        rect.center().y - g_prev.size().y * 0.5,
    );

    let animating = t < 1.0;

    // 上半卡：翻牌一开始就是新数字，被下落的旧卡盖住
    paint_text(
        c.ctx,
        p,
        g_cur.clone(),
        pos_cur,
        pal.primary,
        top_half,
        hinge,
        1.0,
    );

    // 下半卡：前一半时间还是旧数字，后一半才换成新数字
    if animating && t < 0.5 {
        paint_text(
            c.ctx, p, g_prev.clone(), pos_prev, pal.primary, bot_half, hinge, 1.0,
        );
    } else {
        paint_text(
            c.ctx,
            p,
            g_cur.clone(),
            pos_cur,
            pal.primary,
            bot_half,
            hinge,
            1.0,
        );
    }

    // 翻动中的那张卡
    if animating {
        let (s, clip, galley, gpos, flap) = if t < 0.5 {
            let s = 1.0 - t / 0.5;
            let flap = Rect::from_min_max(
                pos2(rect.left(), hinge - rect.height() * 0.5 * s),
                pos2(rect.right(), hinge),
            );
            (s, top_half, g_prev.clone(), pos_prev, flap)
        } else {
            let s = (t - 0.5) / 0.5;
            let flap = Rect::from_min_max(
                pos2(rect.left(), hinge),
                pos2(rect.right(), hinge + rect.height() * 0.5 * s),
            );
            (s, bot_half, g_cur.clone(), pos_cur, flap)
        };

        paint_text(c.ctx, p, galley, gpos, pal.primary, clip, hinge, s);

        // 越接近铰链越暗，模拟背光
        let a = (25.0 + 95.0 * (1.0 - s)) as u8;
        p.rect_filled(flap, 0.0, Color32::from_black_alpha(a));
    }

    // 中缝
    let w = (short * 0.0035).max(1.0);
    p.line_segment(
        [
            pos2(rect.left() + short * 0.004, hinge),
            pos2(rect.right() - short * 0.004, hinge),
        ],
        Stroke::new(w, pal.bg),
    );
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
