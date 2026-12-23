//! Пути, настройки и каталог — то же, что launcher/common.py и catalog() в mimi_launcher.py.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

pub const NO_WINDOW: u32 = 0x0800_0000;
/// Канал Typh на YouTube (@crispytyph): добавлять можно только его ролики.
pub const TYPH_CHANNEL_ID: &str = "UCdARcqAEmGmU9ppAx8KHiVQ";

/// MIMI_DATA_DIR задают только тесты: тогда программа не трогает систему (движок, автозапуск, экран блокировки).
pub fn sandboxed() -> bool {
    std::env::var_os("MIMI_DATA_DIR").is_some()
}

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("MIMI_DATA_DIR") {
        return PathBuf::from(dir);
    }
    std::env::var_os("LOCALAPPDATA")
        .map_or_else(app_dir, PathBuf::from)
        .join("MimiWallpapers")
}

pub fn video_dir() -> PathBuf {
    data_dir().join("videos")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

/// Файл рядом с программой, а при разработке — в корне репозитория.
pub fn resource(name: &str) -> Option<PathBuf> {
    let dev_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    [app_dir(), app_dir().join("resources"), dev_root]
        .into_iter()
        .map(|d| d.join(name))
        .find(|p| p.exists())
}

/// yt-dlp / ffmpeg / ffprobe / mpv: из папки программы, из папки winget или из PATH.
pub fn tool(name: &str) -> PathBuf {
    // Только для тестов (с MIMI_DATA_DIR): подмена утилиты скриптом-заглушкой, например MIMI_TOOL_YT_DLP
    if sandboxed() {
        if let Some(p) = std::env::var_os(format!(
            "MIMI_TOOL_{}",
            name.to_uppercase().replace('-', "_")
        )) {
            return PathBuf::from(p);
        }
    }
    let exe = format!("{name}.exe");
    let mut dirs = vec![app_dir().join("tools"), app_dir()];
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join(r"Microsoft\WinGet\Links"));
    }
    let program_files =
        std::env::var_os("ProgramFiles").unwrap_or_else(|| r"C:\Program Files".into());
    dirs.push(PathBuf::from(program_files).join("MPV Player"));
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    dirs.into_iter()
        .map(|d| d.join(&exe))
        .find(|p| p.is_file())
        .unwrap_or_else(|| name.into())
}

pub fn tool_found(name: &str) -> bool {
    tool(name).is_absolute()
}

pub fn hidden(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(program);
    c.creation_flags(NO_WINDOW);
    c
}

pub fn video_path(id: &str) -> Option<PathBuf> {
    ["mkv", "webm", "mp4"]
        .iter()
        .map(|ext| video_dir().join(format!("{id}.{ext}")))
        .find(|p| p.exists())
}

pub fn preview_path(id: &str) -> PathBuf {
    video_dir().join(format!("{id}_preview.mp4"))
}

pub type Config = Map<String, Value>;

pub fn defaults() -> Config {
    let Value::Object(map) = json!({ "sound": false, "volume": 60, "current": null, "extra": [], "autostart": true, "lang": "es", "audio_everywhere": false })
    else {
        unreachable!()
    };
    map
}

/// Настройки поверх значений по умолчанию. Чужие ключи сохраняются: файл общий с движком.
pub fn read_config() -> Config {
    let mut cfg = defaults();
    if let Ok(text) = std::fs::read_to_string(config_path()) {
        if let Ok(Value::Object(file)) = serde_json::from_str(text.trim_start_matches('\u{feff}')) {
            cfg.extend(file);
        }
    }
    cfg
}

/// Целиком и сразу (через временный файл): движок не прочитает половину.
pub fn write_config(cfg: &Config) -> std::io::Result<()> {
    std::fs::create_dir_all(data_dir())?;
    let tmp = config_path().with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(cfg).unwrap_or_default())?;
    std::fs::rename(tmp, config_path())
}

fn default_author() -> String {
    "Typh".into()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub duration: f64,
    #[serde(default = "default_author")]
    pub author: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<String>,
    /// Секунда, с которой начинаются длинные титры: после скачивания их отрезают.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<f64>,
}

pub fn catalog(cfg: &Config) -> Vec<Item> {
    let base: Vec<Item> = resource("catalog.json")
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    let extra: Vec<Item> = cfg
        .get("extra")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();
    let mut out = base;
    for item in extra {
        if !out.iter().any(|b| b.id == item.id)
            && item.channel_id.as_deref() == Some(TYPH_CHANNEL_ID)
        {
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_videos_must_come_from_typh_and_not_repeat() {
        let mut cfg = defaults();
        cfg.insert(
            "extra".into(),
            json!([
                { "id": "aaaaaaaaaaa", "title": "ok", "channel_id": TYPH_CHANNEL_ID },
                { "id": "bbbbbbbbbbb", "title": "ajeno", "channel_id": "OTHER" },
                { "id": "4yCRjwSzVHg", "title": "duplicado", "channel_id": TYPH_CHANNEL_ID }
            ]),
        );
        let ids: Vec<String> = catalog(&cfg).into_iter().map(|i| i.id).collect();
        assert!(ids.contains(&"aaaaaaaaaaa".into()));
        assert!(!ids.contains(&"bbbbbbbbbbb".into()));
        assert_eq!(ids.iter().filter(|i| *i == "4yCRjwSzVHg").count(), 1);
    }

    #[test]
    fn catalog_item_defaults() {
        let item: Item = serde_json::from_value(json!({ "id": "x", "title": "t" })).unwrap();
        assert_eq!(
            (item.author.as_str(), item.duration, item.end),
            ("Typh", 0.0, None)
        );
    }

    #[test]
    fn config_keeps_keys_it_does_not_know() {
        let dir = std::env::temp_dir().join(format!("mimi-cfg-{}", std::process::id()));
        std::env::set_var("MIMI_DATA_DIR", &dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            config_path(),
            "\u{feff}{\"volume\": 33, \"future_key\": [1, 2]}",
        )
        .unwrap();
        let mut cfg = read_config();
        assert_eq!(cfg["volume"], 33);
        assert_eq!(cfg["lang"], "es"); // lo que falta se completa
        cfg.insert("sound".into(), json!(true));
        write_config(&cfg).unwrap();
        let again = read_config();
        assert_eq!(again["future_key"], json!([1, 2]));
        assert_eq!(again["sound"], true);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
