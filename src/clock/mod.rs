pub mod analog;
pub mod digital;
pub mod flip;

use crate::{config::Config, theme};
use chrono::{DateTime, Datelike, Local, Weekday};
use eframe::egui::{self, Painter, Rect};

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

pub fn date_text(now: &DateTime<Local>) -> String {
    format!(
        "{}年{}月{}日  {}",
        now.year(),
        now.month(),
        now.day(),
        weekday_cn(now.weekday())
    )
}
