//! Пути, настройки, журнал и внешние программы — то же, что launcher/common.py.

use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

pub const NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub sound: bool,
    pub volume: i64,
    pub current: Option<String>,
    pub audio_everywhere: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            sound: false,
            volume: 60,
            current: None,
            audio_everywhere: false,
        }
    }
}

impl Config {
    /// None — файл сейчас недописан или повреждён.
    pub fn parse(text: &str) -> Option<Config> {
        let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        let v = v.as_object()?;
        let d = Config::default();
        let flag = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
        Some(Config {
            sound: flag("sound"),
            volume: v.get("volume").and_then(Value::as_f64).map_or(d.volume, |x| x as i64),
            current: v
                .get("current")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(String::from),
            audio_everywhere: flag("audio_everywhere"),
        })
    }

    pub fn read() -> Option<Config> {
        match std::fs::read_to_string(data_dir().join("config.json")) {
            Ok(text) => Config::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Config::default()),
            Err(_) => None,
        }
    }
}

pub fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

pub fn data_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map_or_else(app_dir, PathBuf::from)
        .join("MimiWallpapers")
}

pub fn video_in(dir: &Path, current: Option<&str>) -> Option<PathBuf> {
    let current = current?;
    ["mkv", "mp4", "webm"]
        .iter()
        .map(|ext| dir.join(format!("{current}.{ext}")))
        .find(|p| p.exists())
}

/// yt-dlp / ffmpeg / mpv: из папки программы, из папки winget или из PATH.
pub fn tool(name: &str) -> PathBuf {
    let exe = format!("{name}.exe");
    let mut dirs = vec![app_dir().join("tools"), app_dir()];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join(r"Microsoft\WinGet\Links"));
    }
    let program_files = std::env::var_os("ProgramFiles").unwrap_or_else(|| r"C:\Program Files".into());
    dirs.push(PathBuf::from(program_files).join("MPV Player"));
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    dirs.into_iter()
        .map(|d| d.join(&exe))
        .find(|p| p.is_file())
        .unwrap_or_else(|| name.into())
}

pub fn hidden(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(program);
    c.creation_flags(NO_WINDOW);
    c
}

pub fn log(message: impl AsRef<str>) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("engine.log"))
    {
        // SAFETY: GetLocalTime только заполняет переданную структуру
        let t = unsafe {
            let mut t = std::mem::zeroed();
            windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t);
            t
        };
        let _ = writeln!(
            f,
            "{:02}:{:02}:{:02} {}",
            t.wHour,
            t.wMinute,
            t.wSecond,
            message.as_ref()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_launcher_config_with_bom() {
        let c =
            Config::parse("\u{feff}{\"sound\": true, \"volume\": 35, \"current\": \"abc\", \"lang\": \"es\"}").unwrap();
        assert_eq!(
            c,
            Config {
                sound: true,
                volume: 35,
                current: Some("abc".into()),
                audio_everywhere: false
            }
        );
    }

    #[test]
    fn half_written_config_is_rejected() {
        assert_eq!(Config::parse("{\"sound\": tr"), None);
    }

    #[test]
    fn null_current_means_wallpaper_off() {
        assert_eq!(Config::parse("{\"current\": null}").unwrap().current, None);
    }

    #[test]
    fn missing_fields_get_defaults() {
        assert_eq!(Config::parse("{}"), Some(Config::default()));
    }

    #[test]
    fn fractional_volume_is_truncated() {
        assert_eq!(Config::parse("{\"volume\": 42.9}").unwrap().volume, 42);
    }

    #[test]
    fn non_object_is_rejected() {
        assert_eq!(Config::parse("[1, 2]"), None);
        assert_eq!(Config::parse(""), None);
    }

    #[test]
    fn video_is_found_by_id_preferring_mkv() {
        let dir = std::env::temp_dir().join(format!("mimi-video-in-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(video_in(&dir, Some("abc")), None);
        std::fs::write(dir.join("abc.webm"), b"").unwrap();
        assert_eq!(video_in(&dir, Some("abc")), Some(dir.join("abc.webm")));
        std::fs::write(dir.join("abc.mkv"), b"").unwrap();
        assert_eq!(video_in(&dir, Some("abc")), Some(dir.join("abc.mkv")));
        assert_eq!(video_in(&dir, None), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
