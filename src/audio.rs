use std::path::PathBuf;

/// 内置提示音（三声清铃，16000Hz 单声道，约 30KB）
const BUILTIN: &[u8] = include_bytes!("../assets/alert.wav");

pub fn builtin_path() -> PathBuf {
    crate::config::exe_dir().join("CClock-alert.wav")
}

/// 把内置音落到 exe 旁边。失败也不报错，播放时会退回内存。
pub fn ensure_builtin() {
    let p = builtin_path();
    if !p.exists() {
        let _ = std::fs::write(&p, BUILTIN);
    }
}

/// 播一遍。custom 为空或找不到文件时用内置音。跟随系统音量。
pub fn play(custom: &str) {
    ensure_builtin();
    let mut path = if custom.trim().is_empty() {
        builtin_path()
    } else {
        PathBuf::from(custom)
    };
    if !path.exists() {
        path = builtin_path();
    }
    #[cfg(windows)]
    play_file(&path);
    #[cfg(not(windows))]
    let _ = &path;
}

pub fn stop() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Media::Audio::PlaySoundW;
        let _ = PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0);
    }
}

#[cfg(windows)]
fn play_file(path: &std::path::Path) {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Media::Audio::PlaySoundW;

    const SND_ASYNC: u32 = 0x0001;
    const SND_NODEFAULT: u32 = 0x0002;
    const SND_FILENAME: u32 = 0x00020000;

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let _ = PlaySoundW(wide.as_ptr(), std::ptr::null_mut(), SND_FILENAME | SND_ASYNC | SND_NODEFAULT);
    }
}
