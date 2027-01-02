pub mod analog;
pub mod digital;
pub mod flip;

use crate::{config::Config, theme};
use chrono::{DateTime, Datelike, Local, Timelike, Weekday};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Painter, Rect};

pub struct Ctx<'a> {
    pub ctx: &'a egui::Context,
    pub painter: &'a Painter,
    pub rect: Rect,
    /// 屏幕短边，所有尺寸的比例基准
    pub short: f32,
    pub pal: theme::Palette,
    pub cfg: &'a Config,
    pub now: DateTime<Local>,
    pub flip: &'a flip::FlipState,
}

pub fn draw(c: &Ctx) {
    match c.cfg.dial.as_str() {
        "analog" => analog::draw(c),
        "flip" => flip::draw(c),
        _ => digital::draw(c),
    }
}

pub fn weekday_cn(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "星期一",
        Weekday::Tue => "星期二",
        Weekday::Wed => "星期三",
        Weekday::Thu => "星期四",
        Weekday::Fri => "星期五",
        Weekday::Sat => "星期六",
        Weekday::Sun => "星期日",
    }
}

/// 日期块的总高：日期行（含星期胶囊）+ 间隔 + 问候行
/// 日期区的整体缩放：比主字号小一点，不抢钟面的镜头。
const DATE_SCALE: f32 = 0.88;

pub fn date_block_height(date_font: f32) -> f32 {
    let f = date_font * DATE_SCALE;
    f * 1.35 + f * 0.32 + f * 0.85
}

/// 让颜色向背景靠一点，看起来“淡一些”。深色、浅色主题都不会变得看不清。
fn fade_to_bg(c: Color32, bg: Color32, t: f32) -> Color32 {
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(
        mix(c.r(), bg.r()),
        mix(c.g(), bg.g()),
        mix(c.b(), bg.b()),
    )
}

/// 按当前时段给一句问候
pub fn greeting(hour: u32) -> &'static str {
    match hour {
        5..=7 => "早上好，新的一天开始了",
        8..=10 => "上午好，来专注一会儿吧",
        11..=12 => "中午好，记得吃午饭",
        13..=16 => "下午好，来一个番茄钟？",
        17..=18 => "傍晚好，收个尾",
        19..=22 => "晚上好，别熬太晚",
        _ => "夜深了，早点休息",
    }
}

/// 画一整块日期区域：
/// 第一行是「2027年1月2日」+ 包着星期几的圆角胶囊（带阴影），
/// 第二行是按时间变化的问候，字号比日期小、颜色比日期淡。
/// `top` 是这一块的上边缘，`cx` 是水平中心。
pub fn draw_date_block(c: &Ctx, cx: f32, top: f32, date_font: f32) {
    let p = c.painter;
    let pal = c.pal;
    let dt = &c.now;
    let date_font = date_font * DATE_SCALE;

    let line_h = date_font * 1.35;
    let week_font = date_font * 0.70;

    let date_str = format!("{}年{}月{}日", dt.year(), dt.month(), dt.day());
    let week_str = weekday_cn(dt.weekday());

    let g_date = p.layout_no_wrap(date_str, theme::cjk_font(date_font), pal.secondary);
    let g_week = p.layout_no_wrap(week_str.to_owned(), theme::cjk_font(week_font), pal.primary);

    let pad_x = date_font * 0.42;
    let pill_w = g_week.size().x + pad_x * 2.0;
    let gap = date_font * 0.38;
    let date_w = g_date.size().x;

    let total = date_w + gap + pill_w;
    let left = cx - total * 0.5;
    let line_cy = top + line_h * 0.5;

    p.galley(
        pos2(left, line_cy - g_date.size().y * 0.5),
        g_date,
        pal.secondary,
    );

    // 星期胶囊：阴影强度跟设置里的「阴影强度」走，和翻页卡片保持一致
    let pill = Rect::from_min_size(pos2(left + date_w + gap, top), vec2(pill_w, line_h));
    let r = line_h * 0.5;
    let strength = c.cfg.shadow.clamp(0.0, 1.0);
    if strength > 0.004 {
        let sun = if c.cfg.shadow_follow_time {
            theme::sun_shadow(dt.hour() as f32 + dt.minute() as f32 / 60.0)
        } else {
            theme::SunShadow::FIXED_DOWN
        };
        let spread = line_h * 0.26 * strength * sun.len.clamp(0.3, 1.6);
        let dir = vec2(sun.dir_x, 0.55);
        let steps = 6;
        for i in (0..steps).rev() {
            let g = spread * (i as f32 + 1.0) / steps as f32;
            let alpha = (16.0 * strength * sun.alpha).clamp(1.0, 38.0) as u8;
            p.rect_filled(
                pill.translate(dir * g).expand(g),
                r + g,
                Color32::from_black_alpha(alpha),
            );
        }
    }
    p.rect_filled(pill, r, pal.outline);
    // 中文字形的度量偏上，往下补一点才视觉居中
    p.text(
        pos2(pill.center().x, pill.center().y + week_font * 0.055),
        Align2::CENTER_CENTER,
        week_str,
        theme::cjk_font(week_font),
        pal.primary,
    );

    // 问候：更小、更淡
    let greet_font = date_font * 0.60;
    let gy = top + line_h + date_font * 0.32 + greet_font * 0.65;
    p.text(
        pos2(cx, gy),
        Align2::CENTER_CENTER,
        greeting(dt.hour()),
        theme::cjk_font(greet_font),
        fade_to_bg(pal.secondary, pal.bg, 0.35),
    );
}
