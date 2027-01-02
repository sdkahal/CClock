use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pomodoro {
    pub focus_min: u32,
    pub short_break_min: u32,
    pub long_break_min: u32,
    pub long_every: u32,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            focus_min: 25,
            short_break_min: 5,
            long_break_min: 15,
            long_every: 4,
        }
    }
}

/// 用户手改过的颜色，存成 "#RRGGBB"，缺省则用主题预设。
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomColors {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// 主题 id: midnight / minimal / amber / celadon / cyber
    pub theme: String,
    /// 表盘: digital / analog / flip
    pub dial: String,
    pub hour24: bool,
    pub show_seconds: bool,
    pub show_date: bool,
    /// 显示器设备名，空字符串表示自动挑非主屏
    pub monitor: String,
    /// 圆角大小，以 1280x800 为基准的像素值
    pub corner_radius: f32,
    /// 阴影强度 0..1
    pub shadow: f32,
    /// 自定义提示音 wav 路径，空字符串 = 内置音
    pub sound: String,
    /// 提醒遮罩闪烁秒数
    pub flash_secs: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<CustomColors>,
    pub pomodoro: Pomodoro,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "midnight".to_owned(),
            dial: "digital".to_owned(),
            hour24: true,
            show_seconds: true,
            show_date: true,
            monitor: String::new(),
            corner_radius: 14.0,
            shadow: 0.30,
            sound: String::new(),
            flash_secs: 3.0,
            custom: None,
            pomodoro: Pomodoro::default(),
        }
    }
}

/// exe 所在目录；配置、日志都放这里，保证整目录拷走就能搬家。
pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

impl Config {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// 先写 .tmp 再替换，断电不会把正式文件写坏。
    pub fn save(&self, path: &Path) {
        let Ok(text) = toml::to_string_pretty(self) else {
            return;
        };
        let tmp = path.with_extension("toml.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }
}
