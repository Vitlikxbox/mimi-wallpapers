//! Mimi Wallpapers — лаунчер (Tauri). Команды для интерфейса: каталог, загрузка, применение обоев.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod download;
mod system;

use serde::Serialize;
use serde_json::{json, Value};

use core::{
    catalog, hidden, preview_path, read_config, tool, tool_found, video_path, write_config, Item,
    TYPH_CHANNEL_ID,
};

#[derive(Serialize)]
struct Entry {
    #[serde(flatten)]
    item: Item,
    downloaded: bool,
    video: Option<String>,
    preview: Option<String>,
}

#[derive(Serialize)]
struct State {
    items: Vec<Entry>,
    config: core::Config,
    mpv_ok: bool,
    /// yt-dlp и ffmpeg найдены (без них нельзя скачивать)
    tools_ok: bool,
    engine_ok: bool,
    sandboxed: bool,
}

fn entry(item: Item) -> Entry {
    let video = video_path(&item.id);
    let preview = Some(preview_path(&item.id)).filter(|p| p.exists());
    Entry {
        downloaded: video.is_some(),
        video: video.map(|p| p.to_string_lossy().into_owned()),
        preview: preview.map(|p| p.to_string_lossy().into_owned()),
        item,
    }
}

#[tauri::command]
fn get_state() -> State {
    let config = read_config();
    State {
        items: catalog(&config).into_iter().map(entry).collect(),
        mpv_ok: tool_found("mpv"),
        tools_ok: tool_found("yt-dlp") && tool_found("ffmpeg"),
        engine_ok: system::engine_path().is_some(),
        sandboxed: core::sandboxed(),
        config,
    }
}

/// Интерфейс может менять только эти ключи; остальные принадлежат движку/лаунчеру.
#[tauri::command]
fn set_settings(patch: serde_json::Map<String, Value>) -> Result<(), String> {
    let mut cfg = read_config();
    for key in ["sound", "volume", "audio_everywhere", "lang"] {
        if let Some(v) = patch.get(key) {
            cfg.insert(key.into(), v.clone());
        }
    }
    write_config(&cfg).map_err(|e| e.to_string())
}

/// Ошибки — ключи i18n (интерфейс переводит сам), чтобы текст был на всех трёх языках.
/// Строка `channel_id|channel|duration|title` от yt-dlp → запись каталога (только каналы Typh).
fn parse_info(line: &str, url: &str) -> Result<Item, String> {
    let mut parts = line.splitn(4, '|');
    let (channel_id, channel, duration, title) = (
        parts.next().unwrap_or(""),
        parts.next().unwrap_or(""),
        parts.next().unwrap_or(""),
        parts.next().unwrap_or(""),
    );
    if channel_id != TYPH_CHANNEL_ID {
        return Err(format!("only_typh|{channel}"));
    }
    let id = url
        .split(['=', '/', '&', '?'])
        .find(|s| {
            s.len() == 11
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
        .ok_or("no_info")?;
    Ok(Item {
        id: id.into(),
        title: title.into(),
        duration: duration.parse().unwrap_or(0.0),
        author: "Typh".into(),
        channel_id: Some(channel_id.into()),
        end: None,
    })
}

#[tauri::command]
fn add_video(url: String) -> Result<Item, String> {
    let out = hidden(tool("yt-dlp"))
        .args([
            "--skip-download",
            "--no-playlist",
            "--print",
            "%(channel_id)s|%(channel)s|%(duration)s|%(title)s",
            url.trim(),
        ])
        .output()
        .map_err(|_| "no_info".to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text
        .lines()
        .next()
        .filter(|_| out.status.success())
        .ok_or("no_info")?;
    let item = parse_info(line, &url)?;
    let mut cfg = read_config();
    if !catalog(&cfg).iter().any(|i| i.id == item.id) {
        let mut extra = cfg
            .get("extra")
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
        extra.push(serde_json::to_value(&item).map_err(|e| e.to_string())?);
        cfg.insert("extra".into(), Value::Array(extra));
        write_config(&cfg).map_err(|e| e.to_string())?;
    }
    Ok(item)
}

fn find(id: &str) -> Result<Item, String> {
    catalog(&read_config())
        .into_iter()
        .find(|i| i.id == id)
        .ok_or_else(|| "no_info".into())
}

#[tauri::command]
fn download_video(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let item = find(&id)?;
    std::thread::spawn(move || download::run(app, item));
    Ok(())
}

#[tauri::command]
fn delete_video(id: String) -> Result<(), String> {
    let cfg = read_config();
    if cfg.get("current").and_then(Value::as_str) == Some(id.as_str()) {
        return Err("in_use".into());
    }
    for p in [video_path(&id), Some(preview_path(&id))]
        .into_iter()
        .flatten()
    {
        let _ = std::fs::remove_file(p);
    }
    Ok(())
}

/// Движок следит за config.json и сам переключит обои; если он не запущен — запускаем.
#[tauri::command]
fn apply_wallpaper(id: String) -> Result<(), String> {
    if video_path(&id).is_none() {
        return Err("no_info".into());
    }
    let mut cfg = read_config();
    cfg.insert("current".into(), json!(id));
    write_config(&cfg).map_err(|e| e.to_string())?;
    system::start_engine()?;
    if cfg
        .get("autostart")
        .and_then(Value::as_bool)
        .unwrap_or(true)
    {
        let _ = system::set_autostart(true);
    }
    Ok(())
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<(), String> {
    let mut cfg = read_config();
    cfg.insert("autostart".into(), json!(enabled));
    write_config(&cfg).map_err(|e| e.to_string())?;
    system::set_autostart(enabled)
}

#[tauri::command]
fn video_duration(id: String) -> f64 {
    let Some(video) = video_path(&id) else {
        return 0.0;
    };
    hidden(tool("ffprobe"))
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "csv=p=0",
        ])
        .arg(video)
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok())
        .unwrap_or(0.0)
}

#[tauri::command]
fn set_lockscreen(id: String, seconds: f64) -> Result<(), String> {
    let video = video_path(&id).ok_or("no_info")?;
    let png = core::data_dir().join("lockscreen.png");
    let ok = hidden(tool("ffmpeg"))
        .args([
            "-y",
            "-v",
            "error",
            "-ss",
            &seconds.max(0.0).to_string(),
            "-i",
        ])
        .arg(&video)
        .args(["-frames:v", "1"])
        .arg(&png)
        .status()
        .is_ok_and(|s| s.success());
    if !ok || !png.exists() {
        return Err("no_info".into());
    }
    system::set_lockscreen(&png)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_state,
            set_settings,
            add_video,
            download_video,
            delete_video,
            apply_wallpaper,
            set_autostart,
            video_duration,
            set_lockscreen
        ])
        .run(tauri::generate_context!())
        .expect("error while running Mimi Wallpapers launcher");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_typh_video_and_takes_the_id_from_any_link_shape() {
        let line = format!("{TYPH_CHANNEL_ID}|Typh|24|NEW MEME | part 2");
        for url in [
            "https://www.youtube.com/watch?v=abc_DEF-123&t=5",
            "https://youtu.be/abc_DEF-123",
            "https://youtube.com/shorts/abc_DEF-123?x=1",
        ] {
            let item = parse_info(&line, url).unwrap();
            assert_eq!(
                (item.id.as_str(), item.duration, item.title.as_str()),
                ("abc_DEF-123", 24.0, "NEW MEME | part 2")
            );
        }
    }

    #[test]
    fn rejects_other_channels_with_their_name() {
        assert_eq!(
            parse_info("UCother|Someone|10|x", "https://youtu.be/abc_DEF-123").unwrap_err(),
            "only_typh|Someone"
        );
    }

    #[test]
    fn rejects_links_without_a_video_id() {
        assert_eq!(
            parse_info(
                &format!("{TYPH_CHANNEL_ID}|Typh|1|x"),
                "https://youtube.com/@typh"
            )
            .unwrap_err(),
            "no_info"
        );
    }
}
