use super::{draw_date_block, Ctx};
use crate::theme::{self, rel, Palette};
use chrono::Timelike;
use eframe::egui::{
    self, pos2, vec2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Stroke,
};
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

/// 一次翻页的总时长（秒）
const FLIP_SECS: f64 = 0.60;

/// 时 / 分 / 秒各一张卡。
/// 两种翻法：
/// - digit：卡里两位数字各自一块翻片，只翻真的变了的那位
/// - group：两位数字共用一整块翻片，这一组只要有一位变了就整块翻
pub struct FlipState {
    digits: [u8; 6],
    prev: [u8; 6],
    start: [Option<f64>; 6],
    t: [f32; 6],
    gstart: [Option<f64>; 3],
    gt: [f32; 3],
    /// 每组开始翻牌那一刻的整组快照，供“两位一起翻”时显示旧数字
    gprev: [(u8, u8); 3],
}

fn advance(start: &mut Option<f64>, now_t: f64) -> f32 {
    match start {
        Some(s) => {
            let v = (((now_t - *s) / FLIP_SECS).clamp(0.0, 1.0)) as f32;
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
            gstart: [None; 3],
            gt: [1.0; 3],
            gprev: [(0, 0); 3],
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
        let before = self.digits;
        let mut group_changed = [false; 3];
        for i in 0..6 {
            if self.digits[i] != want[i] {
                self.prev[i] = self.digits[i];
                self.digits[i] = want[i];
                self.start[i] = Some(now_t);
                group_changed[i / 2] = true;
            }
            self.t[i] = advance(&mut self.start[i], now_t);
        }
        for g in 0..3 {
            if group_changed[g] {
                self.gprev[g] = (before[g * 2], before[g * 2 + 1]);
                self.gstart[g] = Some(now_t);
            }
            self.gt[g] = advance(&mut self.gstart[g], now_t);
        }
    }

    pub fn animating(&self) -> bool {
        self.start.iter().any(|s| s.is_some()) || self.gstart.iter().any(|s| s.is_some())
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
    let group = c.cfg.flip_grain == "group";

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
        draw_card(
            c,
            card,
            cells,
            digits,
            c.flip.gprev[g],
            c.flip.gt[g],
            group,
            radius,
            font_size,
            &pal,
        );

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

    if c.cfg.show_date {
        let date_font = short * rel::DATE;
        draw_date_block(
            c,
            c.rect.center().x,
            cy + card_h * 0.5 + short * 0.045,
            date_font,
        );
    }
}

/// 一张卡：一整块圆角卡体 + 最上层一道中缝。
#[allow(clippy::too_many_arguments)]
fn draw_card(
    c: &Ctx,
    card: Rect,
    cells: [Rect; 2],
    digits: [(u8, u8, f32); 2],
    gprev: (u8, u8),
    gt: f32,
    group: bool,
    radius: f32,
    font_size: f32,
    pal: &Palette,
) {
    let p = c.painter;
    let hinge = card.center().y;
    let seam = (c.short * 0.005).max(2.0);
    let top_pivot = hinge - seam;
    let bot_pivot = hinge + seam;
    let persp = (c.short * 1.8).max(200.0);

    draw_shadow(c, p, card, radius);
    p.rect_filled(card, radius, pal.outline);

    let font = FontId::new(font_size, FontFamily::Proportional);

    if group {
        let build = |pair: (u8, u8)| -> Vec<(Arc<egui::Galley>, Pos2)> {
            [pair.0, pair.1]
                .iter()
                .zip(cells.iter())
                .map(|(v, cell)| {
                    let g = p.layout_no_wrap(v.to_string(), font.clone(), pal.primary);
                    let pos = pos2(
                        cell.center().x - g.size().x * 0.5,
                        card.center().y - g.size().y * 0.5,
                    );
                    (g, pos)
                })
                .collect()
        };
        // 旧数字用“翻牌开始那一刻”的整组快照：
        // 否则没变的那一位会拿自己更早一次变化时留下的旧值。
        let cur = build((digits[0].0, digits[1].0));
        let prev = build(gprev);
        let top_clip = Rect::from_min_max(card.min, pos2(card.right(), top_pivot));
        let bot_clip = Rect::from_min_max(pos2(card.left(), bot_pivot), card.max);

        for (g, pos) in &cur {
            p.with_clip_rect(top_clip).galley(*pos, g.clone(), pal.primary);
        }
        let done = gt >= 1.0;
        let bottom = if done { &cur } else { &prev };
        for (g, pos) in bottom {
            p.with_clip_rect(bot_clip).galley(*pos, g.clone(), pal.primary);
        }

        if !done {
            let a = ease(0.32, 0.04, 0.36, 1.0, gt) * PI;
            if a < FRAC_PI_2 {
                let height = top_pivot - card.top();
                draw_plate(
                    c,
                    card,
                    card.left(),
                    card.right(),
                    top_pivot,
                    height,
                    true,
                    a.cos(),
                    a.sin(),
                    persp,
                    &prev,
                    radius,
                    pal,
                    0.42 * (a / FRAC_PI_2),
                );
            } else {
                let b = PI - a;
                let height = card.bottom() - bot_pivot;
                draw_plate(
                    c,
                    card,
                    card.left(),
                    card.right(),
                    bot_pivot,
                    height,
                    false,
                    b.cos(),
                    b.sin(),
                    persp,
                    &cur,
                    radius,
                    pal,
                    0.42 * (b / FRAC_PI_2),
                );
            }
        }
    } else {
        for (cell, d) in cells.iter().zip(digits.iter()) {
            draw_digit(
                c, card, *cell, d.0, d.1, d.2, top_pivot, bot_pivot, persp, radius, font_size, pal,
            );
        }
    }

    // 中缝画在最上层，翻片转到哪里都盖不住
    p.rect_filled(
        Rect::from_min_max(
            pos2(card.left(), hinge - seam),
            pos2(card.right(), hinge + seam),
        ),
        0.0,
        pal.bg,
    );
}

/// 单个数字：只在这位数字自己的格子里翻。
#[allow(clippy::too_many_arguments)]
fn draw_digit(
    c: &Ctx,
    card: Rect,
    cell: Rect,
    cur: u8,
    prev: u8,
    t: f32,
    top_pivot: f32,
    bot_pivot: f32,
    persp: f32,
    radius: f32,
    font_size: f32,
    pal: &Palette,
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

    let top_clip = Rect::from_min_max(
        pos2(cell.left(), card.top()),
        pos2(cell.right(), top_pivot),
    );
    let bot_clip = Rect::from_min_max(
        pos2(cell.left(), bot_pivot),
        pos2(cell.right(), card.bottom()),
    );

    p.with_clip_rect(top_clip)
        .galley(pos_cur, g_cur.clone(), pal.primary);

    let done = t >= 1.0;
    let (bg_g, bg_pos) = if done {
        (g_cur.clone(), pos_cur)
    } else {
        (g_prev.clone(), pos_prev)
    };
    p.with_clip_rect(bot_clip).galley(bg_pos, bg_g, pal.primary);

    if done {
        return;
    }

    let a = ease(0.32, 0.04, 0.36, 1.0, t) * PI;
    if a < FRAC_PI_2 {
        let height = top_pivot - card.top();
        let items = vec![(g_prev, pos_prev)];
        draw_plate(
            c,
            card,
            cell.left(),
            cell.right(),
            top_pivot,
            height,
            true,
            a.cos(),
            a.sin(),
            persp,
            &items,
            radius,
            pal,
            0.42 * (a / FRAC_PI_2),
        );
    } else {
        let b = PI - a;
        let height = card.bottom() - bot_pivot;
        let items = vec![(g_cur, pos_cur)];
        draw_plate(
            c,
            card,
            cell.left(),
            cell.right(),
            bot_pivot,
            height,
            false,
            b.cos(),
            b.sin(),
            persp,
            &items,
            radius,
            pal,
            0.42 * (b / FRAC_PI_2),
        );
    }
}

/// 绕水平铰链的透视投影：离铰链越远，转动时朝观察者抬得越高，用透视除法缩回去。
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

/// 翻片轮廓：只有外侧两个角是圆的，靠铰链的一边是直角。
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

/// 画一块翻片：板身 + 板上的数字 + 渐变明暗。
#[allow(clippy::too_many_arguments)]
fn draw_plate(
    c: &Ctx,
    card: Rect,
    left: f32,
    right: f32,
    pivot: f32,
    height: f32,
    upward: bool,
    cos_a: f32,
    sin_a: f32,
    persp: f32,
    items: &[(Arc<egui::Galley>, Pos2)],
    radius: f32,
    pal: &Palette,
    shade: f32,
) {
    let p = c.painter;
    if height * cos_a < 0.6 {
        return;
    }

    let cx = (left + right) * 0.5;
    let outer = if upward { pivot - height } else { pivot + height };

    let local = plate_poly(left, right, pivot, height, radius, upward);
    let poly: Vec<Pos2> = local
        .iter()
        .map(|q| proj_point(q.x, q.y, pivot, cx, persp, cos_a, sin_a))
        .collect();

    let bbox = Rect::from_points(&poly);
    let clip = bbox.intersect(card);
    if clip.width() <= 0.5 || clip.height() <= 0.5 {
        return;
    }

    let fp = p.with_clip_rect(clip);
    fp.add(egui::Shape::convex_polygon(poly, pal.outline, Stroke::NONE));

    for (galley, gpos) in items {
        let icx = gpos.x + galley.size().x * 0.5;
        paint_text_projected(c.ctx, &fp, galley.clone(), *gpos, pal.primary, pivot, icx, persp, cos_a, sin_a);
    }

    // 明暗：两端为 0，所以翻片出现和消失的那一帧不会闪亮
    if shade > 0.004 {
        let bands = 6;
        for i in 0..bands {
            let t0 = i as f32 / bands as f32;
            let t1 = (i + 1) as f32 / bands as f32;
            let y0 = pivot + (outer - pivot) * t0;
            let y1 = pivot + (outer - pivot) * t1;
            let quad = [
                proj_point(left, y0, pivot, cx, persp, cos_a, sin_a),
                proj_point(right, y0, pivot, cx, persp, cos_a, sin_a),
                proj_point(right, y1, pivot, cx, persp, cos_a, sin_a),
                proj_point(left, y1, pivot, cx, persp, cos_a, sin_a),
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

/// 把一段文字按同一个投影变换画出来。
#[allow(clippy::too_many_arguments)]
fn paint_text_projected(
    ctx: &egui::Context,
    painter: &Painter,
    galley: Arc<egui::Galley>,
    pos: Pos2,
    color: Color32,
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
    for prim in prims {
        if let egui::epaint::Primitive::Mesh(mut mesh) = prim.primitive {
            for v in &mut mesh.vertices {
                v.pos = proj_point(v.pos.x, v.pos.y, pivot, cx, persp, cos_a, sin_a);
            }
            painter.add(egui::Shape::Mesh(Arc::new(mesh)));
        }
    }
}

/// 卡片投影。方向和长短可以跟着太阳位置变。
fn draw_shadow(c: &Ctx, p: &Painter, rect: Rect, radius: f32) {
    let strength = c.cfg.shadow.clamp(0.0, 1.0);
    if strength <= 0.001 {
        return;
    }
    let sun = if c.cfg.shadow_follow_time {
        theme::sun_shadow(c.now.hour() as f32 + c.now.minute() as f32 / 60.0)
    } else {
        theme::SunShadow::FIXED_DOWN
    };
    // 长度上限：不让阴影拉得太长而被卡片边界裁出一截
    let spread = c.short * 0.035 * strength * sun.len.clamp(0.3, 1.6);
    let dir = vec2(sun.dir_x, 0.55);
    let steps = 8;
    for i in (0..steps).rev() {
        let k = (i as f32 + 1.0) / steps as f32;
        let g = spread * k;
        let alpha = (18.0 * strength * sun.alpha).clamp(1.0, 40.0) as u8;
        let r = rect.translate(dir * g).expand(g);
        p.rect_filled(r, radius + g, Color32::from_black_alpha(alpha));
    }
}
