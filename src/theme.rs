use eframe::egui::Color32;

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

/// 尺寸全部按「屏幕短边」的比例算，基准 1280x800，换屏自动等比缩放。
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

pub fn cjk_font(size: f32) -> eframe::egui::FontId {
    eframe::egui::FontId::new(size, eframe::egui::FontFamily::Name(CJK_FAMILY.into()))
}
