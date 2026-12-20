//! Движок целиком с настоящим mpv и ffmpeg — порт tests/test_engine.py.
//! Тест меняет обои на экране (в конце возвращает картинку), поэтому запускается только явно:
//!     cargo test --test playback -- --ignored
//! Во время теста не открывайте полноэкранные окна.

mod common;

use std::io::{BufRead, BufReader, Write};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::time::Duration;

use common::{wait, Sandbox};
use serde_json::{json, Value};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const PIPE_DIR: &str = r"\\.\pipe\";

/// Каналы mpv этого движка, основной монитор — первым.
fn pipes(engine_pid: u32) -> Vec<String> {
    let prefix = format!("mimi-wallpaper-{engine_pid}-");
    let mut names: Vec<String> = std::fs::read_dir(PIPE_DIR)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with(&prefix))
        .collect();
    names.sort_by_key(|n| n.split('-').nth(3).and_then(|i| i.parse::<usize>().ok()));
    names
}

/// Свойство плеера на основном мониторе.
fn get(engine_pid: u32, property: &str) -> Option<Value> {
    let name = pipes(engine_pid).into_iter().next()?;
    let mut pipe = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!("{PIPE_DIR}{name}"))
        .ok()?;
    let request = format!("{}\n", json!({ "command": ["get_property", property] }));
    pipe.write_all(request.as_bytes()).ok()?;
    let mut reader = BufReader::new(pipe);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let reply: Value = serde_json::from_str(&line).ok()?;
        if reply.get("event").is_none() {
            return reply.get("data").cloned();
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Классы дочерних окон Progman сверху вниз.
fn desktop_order() -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let progman = FindWindowW(wide("Progman").as_ptr(), null());
        let mut child = FindWindowExW(progman, null_mut(), null(), null());
        while !child.is_null() {
            let mut buf = [0u16; 64];
            let n = GetClassNameW(child, buf.as_mut_ptr(), 64);
            out.push(String::from_utf16_lossy(&buf[..n as usize]));
            child = FindWindowExW(progman, child, null(), null());
        }
    }
    out
}

/// Ярлыки выше видео, видео выше любого слоя WorkerW (схема Windows 11 24H2).
fn under_icons() -> bool {
    let order = desktop_order();
    let position = |class: &str| order.iter().position(|c| c == class);
    match (position("SHELLDLL_DefView"), position("MimiWallpaperHost")) {
        (Some(icons), Some(video)) => icons < video && !order[..video].iter().any(|c| c == "WorkerW"),
        _ => false,
    }
}

/// Возвращает обычную картинку рабочего стола после теста.
struct RestoreWallpaper([u16; 520]);

impl RestoreWallpaper {
    fn save() -> RestoreWallpaper {
        let mut buf = [0u16; 520];
        unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, 520, buf.as_mut_ptr().cast(), 0) };
        RestoreWallpaper(buf)
    }
}

impl Drop for RestoreWallpaper {
    fn drop(&mut self) {
        unsafe {
            SystemParametersInfoW(
                SPI_SETDESKWALLPAPER,
                0,
                self.0.as_mut_ptr().cast(),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            )
        };
    }
}

fn make_video(sandbox: &Sandbox, id: &str) {
    let out = sandbox.data().join("videos").join(format!("{id}.mp4"));
    let status = Command::new("ffmpeg")
        .args([
            "-y",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc=size=640x360:rate=30:duration=8",
        ])
        .args(["-f", "lavfi", "-i", "sine=duration=8", "-shortest"])
        .arg(out)
        .status()
        .expect("нужен ffmpeg в PATH");
    assert!(status.success());
}

#[test]
#[ignore = "нужны mpv и ffmpeg; меняет обои на экране"]
fn plays_switches_recovers_and_stops() {
    let secs = Duration::from_secs;
    let sandbox = Sandbox::new("playback");
    make_video(&sandbox, "first");
    make_video(&sandbox, "other");
    let _wallpaper = RestoreWallpaper::save();
    let config = |current: &str, sound: bool| {
        sandbox.config(&format!(
            r#"{{"current": {current}, "sound": {sound}, "audio_everywhere": true}}"#
        ));
    };

    config(r#""first""#, true);
    let mut engine = sandbox.engine();
    let id = engine.0.id();
    let path = || {
        get(id, "path")
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default()
    };

    assert!(
        wait(secs(15), || path().contains("first")),
        "mpv не запустился:\n{}",
        sandbox.log()
    );
    assert!(wait(secs(5), under_icons), "порядок окон: {:?}", desktop_order());
    assert_eq!(get(id, "loop-file"), Some(json!("inf")));
    assert!(wait(secs(8), || get(id, "time-pos")
        .and_then(|v| v.as_f64())
        .is_some_and(|t| t > 0.5)));

    // звук по настройкам
    assert!(wait(secs(5), || get(id, "mute") == Some(json!(false))));
    config(r#""first""#, false);
    assert!(wait(secs(5), || get(id, "mute") == Some(json!(true))));

    // смена ролика без перезапуска плеера
    let before = pipes(id);
    config(r#""other""#, false);
    assert!(wait(secs(10), || path().contains("other")));
    assert_eq!(pipes(id), before);

    // плеер вылетел → движок запускает новый
    let pid = get(id, "pid").and_then(|v| v.as_u64()).expect("pid mpv");
    let killed = Command::new("taskkill")
        .args(["/f", "/pid", &pid.to_string()])
        .output()
        .unwrap();
    assert!(killed.status.success());
    assert!(wait(secs(10), || get(id, "pid")
        .and_then(|v| v.as_u64())
        .is_some_and(|p| p != pid)));
    assert!(wait(secs(5), under_icons), "порядок окон: {:?}", desktop_order());

    // выключение обоев
    config("null", false);
    assert!(engine.exited());
    assert!(wait(secs(5), || pipes(id).is_empty()), "mpv остался работать");
}
