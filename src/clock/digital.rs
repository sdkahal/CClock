use super::{date_text, Ctx};
use crate::theme::{self, rel};
use chrono::Timelike;
use eframe::egui::{pos2, Align2, FontFamily, FontId, Stroke};

pub fn draw(c: &Ctx) {
    let p = c.painter;
    let pal = c.pal;
    let short = c.short;
    let dt = &c.now;

    let hour_text = if c.cfg.hour24 {
        format!("{:02}", dt.hour())
    } else {
        let h = match dt.hour() % 12 {
            0 => 12,
            v => v,
        };
        format!("{:02}", h)
    };
    let min_text = format!("{:02}", dt.minute());
    let sec_text = format!("{:02}", dt.second());

    let font_main = FontId::new(short * rel::MAIN_TIME, FontFamily::Proportional);
    let font_sec = FontId::new(short * rel::MAIN_TIME * 0.42, FontFamily::Proportional);

    // 用 "88" 量宽度：每一格占位固定，秒数变化时整块不左右抽动
    let probe = p.layout_no_wrap("88".to_owned(), font_main.clone(), pal.primary);
    let slot = probe.size().x;
    let h_main = probe.size().y;
    let colon_w = p
        .layout_no_wrap(":".to_owned(), font_main.clone(), pal.primary)
        .size()
        .x;
    let probe_sec = p.layout_no_wrap("88".to_owned(), font_sec.clone(), pal.primary);
    let slot_sec = probe_sec.size().x;
    let h_sec = probe_sec.size().y;

    let show_sec = c.cfg.show_seconds;
    let gap = short * 0.012;
    let mut total = slot * 2.0 + colon_w;
    if show_sec {
        total += gap + slot_sec;
    }

    // 时间块略高于屏幕中心，给底部控制条留位置
    let center_y = c.rect.center().y - short * 0.035;
    let left = c.rect.center().x - total * 0.5;
    let top = center_y - h_main * 0.5;

    // 每格右对齐，数字宽度不同也只在格内变化
    let g_hour = p.layout_no_wrap(hour_text, font_main.clone(), pal.primary);
    p.galley(pos2(left + slot - g_hour.size().x, top), g_hour, pal.primary);

    let g_colon = p.layout_no_wrap(":".to_owned(), font_main.clone(), pal.secondary);
    p.galley(pos2(left + slot, top), g_colon, pal.secondary);

    let x_min = left + slot + colon_w;
    let g_min = p.layout_no_wrap(min_text, font_main.clone(), pal.primary);
    p.galley(
        pos2(x_min + slot - g_min.size().x, top),
        g_min,
        pal.primary,
    );

    if show_sec {
        let x_sec = x_min + slot + gap;
        let sec_top = top + h_main - h_sec;
        let g_sec = p.layout_no_wrap(sec_text, font_sec, pal.secondary);
        p.galley(
            pos2(x_sec + slot_sec - g_sec.size().x, sec_top),
            g_sec,
            pal.secondary,
        );
    }

    if c.cfg.show_date {
        let font_date = theme::cjk_font(short * rel::DATE);
        let date_y = top + h_main + short * 0.085;
        p.text(
            pos2(c.rect.center().x, date_y),
            Align2::CENTER_CENTER,
            date_text(dt),
            font_date,
            pal.secondary,
        );
    }

    // 底部控制条空壳：四个轮次圆点（只画，不接逻辑）
    let bar_h = short * rel::BAR_H;
    let bar_y = c.rect.bottom() - bar_h * 0.6;
    let r = short * 0.009;
    let step = r * 2.8;
    let n = 4;
    let total_d = step * (n as f32 - 1.0);
    let mut x = c.rect.center().x - total_d * 0.5;
    for _ in 0..n {
        p.circle_stroke(pos2(x, bar_y), r, Stroke::new(1.2, pal.secondary));
        x += step;
    }
}
