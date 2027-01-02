use crate::config::Config;
use eframe::egui::{Color32, FontFamily, FontId};

/// 尺寸比例的基准短边（1280x800 那块屏）
pub const BASE_SHORT: f32 = 800.0;

pub fn scale(short: f32) -> f32 {
    short / BASE_SHORT
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub primary: Color32,
    pub secondary: Color32,
    pub accent: Color32,
    pub outline: Color32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeKind {
    Midnight,
    Minimal,
    Amber,
    Celadon,
    Cyber,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 5] = [
        ThemeKind::Midnight,
        ThemeKind::Minimal,
        ThemeKind::Amber,
        ThemeKind::Celadon,
        ThemeKind::Cyber,
    ];

    pub fn id(self) -> &'static str {
        match self {
            ThemeKind::Midnight => "midnight",
            ThemeKind::Minimal => "minimal",
            ThemeKind::Amber => "amber",
            ThemeKind::Celadon => "celadon",
            ThemeKind::Cyber => "cyber",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "minimal" => ThemeKind::Minimal,
            "amber" => ThemeKind::Amber,
            "celadon" => ThemeKind::Celadon,
            "cyber" => ThemeKind::Cyber,
            _ => ThemeKind::Midnight,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::Midnight => "午夜黑",
            ThemeKind::Minimal => "极简白",
            ThemeKind::Amber => "琥珀怀旧",
            ThemeKind::Celadon => "青瓷",
            ThemeKind::Cyber => "赛博霓虹",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            ThemeKind::Midnight => Palette {
                bg: Color32::from_rgb(0x0E, 0x11, 0x16),
                primary: Color32::from_rgb(0xF2, 0xE9, 0xDC),
                secondary: Color32::from_rgb(0x8A, 0x93, 0xA0),
                accent: Color32::from_rgb(0xE8, 0xB4, 0x4A),
                outline: Color32::from_rgb(0x1E, 0x24, 0x2E),
            },
            ThemeKind::Minimal => Palette {
                bg: Color32::from_rgb(0xF7, 0xF8, 0xFA),
                primary: Color32::from_rgb(0x14, 0x17, 0x1C),
                secondary: Color32::from_rgb(0x6B, 0x72, 0x80),
                accent: Color32::from_rgb(0x25, 0x63, 0xEB),
                outline: Color32::from_rgb(0xE1, 0xE5, 0xEB),
            },
            ThemeKind::Amber => Palette {
                bg: Color32::from_rgb(0x24, 0x1A, 0x12),
                primary: Color32::from_rgb(0xFF, 0xB4, 0x4A),
                secondary: Color32::from_rgb(0xB0, 0x79, 0x3C),
                accent: Color32::from_rgb(0xFF, 0x7A, 0x29),
                outline: Color32::from_rgb(0x3A, 0x2A, 0x1C),
            },
            ThemeKind::Celadon => Palette {
                bg: Color32::from_rgb(0xE8, 0xEE, 0xEA),
                primary: Color32::from_rgb(0x1E, 0x2E, 0x28),
                secondary: Color32::from_rgb(0x5C, 0x71, 0x68),
                accent: Color32::from_rgb(0x2E, 0x7D, 0x63),
                outline: Color32::from_rgb(0xCF, 0xDC, 0xD5),
            },
            ThemeKind::Cyber => Palette {
                bg: Color32::from_rgb(0x05, 0x06, 0x0A),
                primary: Color32::from_rgb(0xE6, 0xFB, 0xFF),
                secondary: Color32::from_rgb(0x6E, 0x7A, 0x8A),
                accent: Color32::from_rgb(0x22, 0xD3, 0xEE),
                outline: Color32::from_rgb(0xFF, 0x4F, 0xD8),
            },
        }
    }
}

pub fn parse_hex(s: &str) -> Option<Color32> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

pub fn to_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

/// 预设色 + 用户改过的覆盖色
pub fn resolve(cfg: &Config) -> Palette {
    let mut pal = ThemeKind::from_id(&cfg.theme).palette();
    if let Some(c) = &cfg.custom {
        if let Some(v) = c.bg.as_deref().and_then(parse_hex) {
            pal.bg = v;
        }
        if let Some(v) = c.primary.as_deref().and_then(parse_hex) {
            pal.primary = v;
        }
        if let Some(v) = c.secondary.as_deref().and_then(parse_hex) {
            pal.secondary = v;
        }
        if let Some(v) = c.accent.as_deref().and_then(parse_hex) {
            pal.accent = v;
        }
        if let Some(v) = c.outline.as_deref().and_then(parse_hex) {
            pal.outline = v;
        }
    }
    pal
}

/// 尺寸比例：基准 1280x800
pub mod rel {
    pub const MAIN_TIME: f32 = 0.270; // 216 / 800
    pub const DATE: f32 = 0.050; // 40 / 800
    pub const BAR_TEXT: f32 = 0.0275; // 22 / 800
    pub const PAD: f32 = 0.035;
    pub const BAR_H: f32 = 0.070;
    pub const ANALOG_R: f32 = 0.330;
}

/// 中文/日期专用字体族名：一行字里所有字符取自同一字体，基线才不会错位。
pub const CJK_FAMILY: &str = "cclock_cjk_family";

pub fn cjk_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(CJK_FAMILY.into()))
}

/// 阴影描述：方向、长度、浓度。
/// dir_x 为 -1（偏左最多）到 +1（偏右最多），len 是长度倍数，alpha 是浓度倍数。
#[derive(Clone, Copy)]
pub struct SunShadow {
    pub dir_x: f32,
    pub len: f32,
    pub alpha: f32,
}

impl SunShadow {
    /// 不跟时间时的样子：正下方、常规长度、正常浓度。
    pub const FIXED_DOWN: SunShadow = SunShadow {
        dir_x: 0.0,
        len: 1.0,
        alpha: 1.0,
    };

    /// 夜间月光：正下方、短一点、很淡。
    pub const MOONLIGHT: SunShadow = SunShadow {
        dir_x: 0.0,
        len: 0.45,
        alpha: 0.30,
    };
}

/// 一天里的关键帧：(时刻, 方向, 长度, 浓度)
/// 太阳东升西落，所以早上偏左、正午正下、傍晚偏右；太阳越低影子越长。
const SUN_KEYS: [(f32, f32, f32, f32); 7] = [
    (5.0, 0.0, 0.55, 0.35),
    (6.5, -1.0, 1.00, 0.75),
    (9.0, -0.55, 0.80, 0.85),
    (12.0, 0.0, 0.55, 1.00),
    (15.0, 0.55, 0.80, 0.85),
    (17.5, 1.0, 1.00, 0.75),
    (19.0, 0.0, 0.55, 0.35),
];

/// 平滑过渡（两端变化慢、中间快），避免在关键帧处出现拐角。
fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// 按当前时刻（小数小时）取阴影参数。
/// 5:00 之前和 19:00 之后都用月光；中间在相邻关键帧之间插值。
pub fn sun_shadow(hour: f32) -> SunShadow {
    let h = hour.rem_euclid(24.0);
    if h < SUN_KEYS[0].0 || h >= SUN_KEYS[SUN_KEYS.len() - 1].0 {
        return SunShadow::MOONLIGHT;
    }
    for i in 0..SUN_KEYS.len() - 1 {
        let (h0, x0, l0, a0) = SUN_KEYS[i];
        let (h1, x1, l1, a1) = SUN_KEYS[i + 1];
        if h >= h0 && h <= h1 {
            let t = smoothstep((h - h0) / (h1 - h0));
            return SunShadow {
                dir_x: x0 + (x1 - x0) * t,
                len: l0 + (l1 - l0) * t,
                alpha: a0 + (a1 - a0) * t,
            };
        }
    }
    SunShadow::MOONLIGHT
}
