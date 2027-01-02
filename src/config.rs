use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// 主题 id: midnight / minimal / amber / celadon / cyber
    pub theme: String,
    /// 表盘: digital / analog
    pub dial: String,
    pub hour24: bool,
    pub show_seconds: bool,
    pub show_date: bool,
    /// 显示器设备名，空字符串表示自动挑非主屏
    pub monitor: String,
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
