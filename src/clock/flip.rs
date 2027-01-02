use super::{date_text, Ctx};
use crate::theme::{self, rel, Palette};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Stroke};
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

/// 一次翻页的总时长（秒）。上片落下与下片展开共用同一条时间轴。
const FLIP_SECS: f64 = 0.60;

/// 时 / 分 / 秒各一张卡，卡里两位数字各自独立翻。
pub struct FlipState {
    digits: [u8; 6],
    prev: [u8; 6],
    start: [Option<f64>; 6],
    t: [f32; 6],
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
            self.t[i] = match self.start[i] {
                Some(s) => {
                    let v = (((now_t - s) / FLIP_SECS).clamp(0.0, 1.0)) as f32;
                    if v >= 1.0 {
                        self.start[i] = None;
                    }
                    v
                }
                None => 1.0,
            };
        }
    }

    pub fn animating(&self) -> bool {
        self.start.iter().any(|s| s.is_some())
    }
}

/// 三次贝塞尔缓动。用二分反解 x，精度足够。
fn ease(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let bx = |t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * x1 + 3.0 * u * t * t * x2 + t * t * t
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..14 {
        let mid = (lo + hi) * 0.5;
        if bx(mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let t = (lo + hi) * 0.5;
    let u = 1.0 - t;
    3.0 * u * u * t * y1 + 3.0 * u * t * t * y2 + t * t * t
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
            (c.flip.digits[g * 2], c.flip.prev[g * 2], c.flip.t[g * 2]),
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

/// 一张卡：一整块圆角卡体 + 中间一道缝，卡里两位数字各自翻。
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
    let hinge = card.center().y;
    let seam = (c.short * 0.005).max(2.0);

    draw_shadow(p, card, radius, c.cfg.shadow, c.short);
    p.rect_filled(card, radius, pal.outline);

    for (cell, digit) in cells.iter().zip(digits.iter()) {
        draw_digit(c, card, *cell, digit.0, digit.1, digit.2, radius, font_size, pal);
    }

    // 中缝画在最上层，翻片转到哪里都盖不住
    p.rect_filled(
        Rect::from_min_max(pos2(card.left(), hinge - seam), pos2(card.right(), hinge + seam)),
        0.0,
        pal.bg,
    );
}

/// 绕水平铰链的透视投影：
/// 离铰链越远，转动时朝观察者抬得越高，用透视除法把它缩回去。
fn proj_point(x: f32, y: f32, pivot: f32, cx: f32, persp: f32, cos_a: f32, sin_a: f32) -> Pos2 {
    let u = y - pivot;
    let z = u.abs() * sin_a;
    let f = persp / (persp - z).max(1.0);
    pos2(cx + (x - cx) * f, pivot + u * cos_a * f)
}

fn arc(out: &mut Vec<Pos2>, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    let steps = 4;
    for i in 0..=steps {
        let a = a0 + (a1 - a0) * i as f32 / steps as f32;
        out.push(pos2(cx + r * a.cos(), cy + r * a.sin()));
    }
}

/// 翻片的轮廓：只有外侧两个角是圆的，靠铰链的一边是直角。
fn plate_poly(left: f32, right: f32, pivot: f32, height: f32, r: f32, upward: bool) -> Vec<Pos2> {
    let mut out: Vec<Pos2> = Vec::with_capacity(24);
    let rr = r.clamp(0.0, (height * 0.45).min((right - left) * 0.45));
    if upward {
        let top = pivot - height;
        out.push(pos2(left + rr, top));
        out.push(pos2(right - rr, top));
        arc(&mut out, right - rr, top + rr, rr, -FRAC_PI_2, 0.0);
        out.push(pos2(right, pivot));
        out.push(pos2(left, pivot));
        arc(&mut out, left + rr, top + rr, rr, PI, PI + FRAC_PI_2);
    } else {
        let bot = pivot + height;
        out.push(pos2(left, pivot));
        out.push(pos2(right, pivot));
        arc(&mut out, right - rr, bot - rr, rr, 0.0, FRAC_PI_2);
        out.push(pos2(left + rr, bot));
        arc(&mut out, left + rr, bot - rr, rr, FRAC_PI_2, PI);
    }
    out
}

fn draw_digit(
    c: &Ctx,
    card: Rect,
    cell: Rect,
    cur: u8,
    prev: u8,
    t: f32,
    radius: f32,
    font_size: f32,
    pal: &Palette,
) {
    let p = c.painter;
    let hinge = card.center().y;
    let seam = (c.short * 0.005).max(2.0);
    let top_pivot = hinge - seam;
    let bot_pivot = hinge + seam;
    let cx = cell.center().x;
    let persp = (c.short * 1.8).max(200.0);

    let font = FontId::new(font_size, FontFamily::Proportional);
    let g_cur = p.layout_no_wrap(cur.to_string(), font.clone(), pal.primary);
    let g_prev = p.layout_no_wrap(prev.to_string(), font, pal.primary);
    let pos_cur = pos2(
        cx - g_cur.size().x * 0.5,
        card.center().y - g_cur.size().y * 0.5,
    );
    let pos_prev = pos2(
        cx - g_prev.size().x * 0.5,
        card.center().y - g_prev.size().y * 0.5,
    );

    // 静态上半：永远是新数字（翻片正面向下转时把它逐步露出来）
    p.with_clip_rect(Rect::from_min_max(
        pos2(cell.left(), card.top()),
        pos2(cell.right(), top_pivot),
    ))
    .galley(pos_cur, g_cur.clone(), pal.primary);

    // 静态下半：翻动中还是旧数字，翻完换新数字
    let done = t >= 1.0;
    let (bot_g, bot_pos) = if done {
        (g_cur.clone(), pos_cur)
    } else {
        (g_prev.clone(), pos_prev)
    };
    p.with_clip_rect(Rect::from_min_max(
        pos2(cell.left(), bot_pivot),
        pos2(cell.right(), card.bottom()),
    ))
    .galley(bot_pos, bot_g, pal.primary);

    if done {
        return;
    }

    let a = ease(0.32, 0.04, 0.36, 1.0, t) * PI;
    if a < FRAC_PI_2 {
        // 正面：旧数字的上半，绕上铰链往下转
        let height = top_pivot - card.top();
        let shade = 0.42 * (a / FRAC_PI_2);
        draw_flap(
            c,
            card,
            cell,
            top_pivot,
            height,
            true,
            a.cos(),
            a.sin(),
            persp,
            g_prev,
            pos_prev,
            radius,
            pal,
            shade,
        );
    } else {
        // 背面：新数字的下半，绕下铰链往下展开
        let b = PI - a;
        let height = card.bottom() - bot_pivot;
        let shade = 0.42 * (b / FRAC_PI_2);
        draw_flap(
            c,
            card,
            cell,
            bot_pivot,
            height,
            false,
            b.cos(),
            b.sin(),
            persp,
            g_cur,
            pos_cur,
            radius,
            pal,
            shade,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_flap(
    c: &Ctx,
    card: Rect,
    cell: Rect,
    pivot: f32,
    height: f32,
    upward: bool,
    cos_a: f32,
    sin_a: f32,
    persp: f32,
    galley: Arc<egui::Galley>,
    gpos: Pos2,
    radius: f32,
    pal: &Palette,
    shade: f32,
) {
    let p = c.painter;
    let cx = cell.center().x;

    // 侧立成一条线时不用画
    if height * cos_a < 0.6 {
        return;
    }

    let outer = if upward { pivot - height } else { pivot + height };
    let local = plate_poly(cell.left(), cell.right(), pivot, height, radius, upward);
    let poly: Vec<Pos2> = local
        .iter()
        .map(|q| proj_point(q.x, q.y, pivot, cx, persp, cos_a, sin_a))
        .collect();

    let mut bbox = Rect::NOTHING;
    for q in &poly {
        bbox = bbox.union(*q);
    }
    let clip = bbox.intersect(card);
    if clip.width() <= 0.5 || clip.height() <= 0.5 {
        return;
    }
    let fp = p.with_clip_rect(clip);
    fp.add(egui::Shape::convex_polygon(poly, pal.outline, Stroke::NONE));

    // 片子上的数字跟着片子一起压扁
    paint_text_projected(
        c.ctx,
        &fp,
        galley,
        gpos,
        pal.primary,
        clip,
        pivot,
        cx,
        persp,
        cos_a,
        sin_a,
    );

    // 明暗：两端为 0，所以翻片出现和消失的那一帧不会闪亮
    if shade > 0.004 {
        let bands = 6;
        for i in 0..bands {
            let t0 = i as f32 / bands as f32;
            let t1 = (i + 1) as f32 / bands as f32;
            let y0 = pivot + (outer - pivot) * t0;
            let y1 = pivot + (outer - pivot) * t1;
            let quad = [
                proj_point(cell.left(), y0, pivot, cx, persp, cos_a, sin_a),
                proj_point(cell.right(), y0, pivot, cx, persp, cos_a, sin_a),
                proj_point(cell.right(), y1, pivot, cx, persp, cos_a, sin_a),
                proj_point(cell.left(), y1, pivot, cx, persp, cos_a, sin_a),
            ];
            let mid = (t0 + t1) * 0.5;
            let dark = if upward {
                0.30 + 0.70 * mid
            } else {
                1.0 - 0.70 * mid
            };
            let alpha = (shade * 255.0 * dark).clamp(0.0, 255.0) as u8;
            fp.add(egui::Shape::convex_polygon(
                quad.to_vec(),
                Color32::from_black_alpha(alpha),
                Stroke::NONE,
            ));
        }
    }
}

/// 把一段文字按同一个投影变画出来。
#[allow(clippy::too_many_arguments)]
fn paint_text_projected(
    ctx: &egui::Context,
    painter: &Painter,
    galley: Arc<egui::Galley>,
    pos: Pos2,
    color: Color32,
    clip: Rect,
    pivot: f32,
    cx: f32,
    persp: f32,
    cos_a: f32,
    sin_a: f32,
) {
    let shape = egui::epaint::TextShape::new(pos, galley, color);
    let clipped = egui::epaint::ClippedShape {
        clip_rect: Rect::from_min_max(pos2(-1.0e6, -1.0e6), pos2(1.0e6, 1.0e6)),
        shape: egui::Shape::Text(shape),
    };
    let prims = ctx.tessellate(vec![clipped], ctx.pixels_per_point());
    let target = painter.with_clip_rect(clip);
    for prim in prims {
        if let egui::epaint::Primitive::Mesh(mut mesh) = prim.primitive {
            for v in &mut mesh.vertices {
                v.pos = proj_point(v.pos.x, v.pos.y, pivot, cx, persp, cos_a, sin_a);
            }
            target.add(egui::Shape::Mesh(Arc::new(mesh)));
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
