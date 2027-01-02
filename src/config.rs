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

/// 关掉程序时存下的番茄钟快照，下次打开提示“上次被打断”。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedPomo {
    /// focus / short / long
    pub phase: String,
    pub done_focus: u32,
    pub remaining_secs: u64,
    pub at: i64,
}

impl Default for SavedPomo {
    fn default() -> Self {
        Self {
            phase: "focus".to_owned(),
            done_focus: 0,
            remaining_secs: 0,
            at: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// 主题 id: midnight / minimal / amber / celadon
    pub theme: String,
    /// 表盘: digital / analog / flip
    pub dial: String,
    /// 翻页粒度：digit（每位独立翻）/ group（同一张卡的两位一起翻）
    pub flip_grain: String,
    pub hour24: bool,
    pub show_seconds: bool,
    pub show_date: bool,
    /// 显示器设备名，空字符串表示自动挑非主屏
    pub monitor: String,
    /// 圆角大小，以 1280x800 为基准的像素值
    pub corner_radius: f32,
    /// 阴影强度 0..1
    pub shadow: f32,
    /// 阴影方向和长度是否随时间（太阳位置）变化
    pub shadow_follow_time: bool,
    /// 防烧屏：每隔几分钟把整个钟面微平移几像素
    pub burn_in_shift: bool,
    /// 自定义字体文件路径（空 = 用内置系统字体组合）
    pub font_path: String,
    /// 番茄钟快照（仅在 Running/Paused 时存在）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved_pomo: Option<SavedPomo>,
    /// 自定义提示音 wav 路径，空字符串 = 内置音
    pub sound: String,
    /// 提醒遮罩闪烁秒数
    pub flash_secs: f32,
    /// 窗口模式：true = 小窗，false = 铺满副屏
    pub window_mode: bool,
    /// 开机自启（写注册表当前用户启动项）
    pub autostart: bool,
    /// 全局快捷键：开始/暂停番茄钟
    pub hotkey_pomodoro: String,
    /// 全局快捷键：显示/隐藏窗口
    pub hotkey_hide: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom: Option<CustomColors>,
    pub pomodoro: Pomodoro,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "midnight".to_owned(),
            dial: "digital".to_owned(),
            flip_grain: "digit".to_owned(),
            hour24: true,
            show_seconds: true,
            show_date: true,
            monitor: String::new(),
            corner_radius: 14.0,
            shadow: 0.30,
            shadow_follow_time: true,
            burn_in_shift: true,
            font_path: String::new(),
            saved_pomo: None,
            sound: String::new(),
            flash_secs: 3.0,
            window_mode: false,
            autostart: false,
            hotkey_pomodoro: "ctrl+alt+p".to_owned(),
            hotkey_hide: "ctrl+alt+h".to_owned(),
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
