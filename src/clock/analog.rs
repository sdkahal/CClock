use super::{date_text, Ctx};
use crate::theme::rel;
use chrono::Timelike;
use eframe::egui::{pos2, Align2, FontFamily, FontId, Stroke, Vec2};
use std::f32::consts::TAU;

pub fn draw(c: &Ctx) {
    let p = c.painter;
    let pal = c.pal;
    let short = c.short;
    let radius = short * rel::ANALOG_R;
    let center = pos2(c.rect.center().x, c.rect.center().y - short * 0.02);

    p.circle_stroke(center, radius, Stroke::new(short * 0.0035, pal.outline));

    // 12 个整点刻度 + 48 个分钟刻度
    for i in 0..60 {
        let a = i as f32 / 60.0 * TAU - TAU / 4.0;
        let dir = Vec2::new(a.cos(), a.sin());
        let (len, w) = if i % 5 == 0 {
            (radius * 0.10, short * 0.0045)
        } else {
            (radius * 0.045, short * 0.0018)
        };
        let outer = center + dir * (radius * 0.93);
        let inner = center + dir * (radius * 0.93 - len);
        p.line_segment([inner, outer], Stroke::new(w, pal.secondary));
    }

    let dt = &c.now;
    let sec = dt.second() as f32;
    let min = dt.minute() as f32 + sec / 60.0;
    let hour = (dt.hour() % 12) as f32 + min / 60.0;

    let hand = |frac: f32, len: f32, w: f32, color: eframe::egui::Color32| {
        let a = frac * TAU - TAU / 4.0;
        let end = center + Vec2::new(a.cos(), a.sin()) * len;
        p.line_segment([center, end], Stroke::new(w, color));
    };
    hand(hour / 12.0, radius * 0.48, short * 0.008, pal.primary);
    hand(min / 60.0, radius * 0.72, short * 0.005, pal.primary);
    hand(sec / 60.0, radius * 0.80, short * 0.0025, pal.accent);
    p.circle_filled(center, short * 0.006, pal.accent);

    if c.cfg.show_date {
        let font_date = FontId::new(short * rel::DATE, FontFamily::Proportional);
        p.text(
            pos2(c.rect.center().x, c.rect.bottom() - short * 0.10),
            Align2::CENTER_CENTER,
            date_text(dt),
            font_date,
            pal.secondary,
        );
    }
}
