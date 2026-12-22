//! Движок живых обоев Mimi Wallpapers — порт launcher/engine.py на Rust.
//! Живёт в фоне без окна и следит за config.json, который пишет лаунчер.

#![windows_subsystem = "windows"]

mod config;
mod desktop;
mod player;

use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::time::{Duration, Instant, SystemTime};

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

use config::{data_dir, hidden, log, tool, video_in, Config};
use player::{Job, Player};

const MUTEX_NAME: &str = "Local\\MimiWallpapersEngine";

/// Lively рисует свои обои в то же место рабочего стола.
fn close_lively() {
    let closed = hidden("taskkill")
        .args(["/f", "/im", "Lively.exe"])
        .output()
        .is_ok_and(|o| o.status.success());
    if closed {
        log("Lively Wallpaper закрыта: обои теперь показывает Mimi Wallpapers");
    }
}

/// Кадр ролика как обычная картинка рабочего стола (видна, пока движок не запустился).
fn desktop_picture(video: &Path) {
    let Some(stem) = video.file_stem().and_then(|s| s.to_str()) else {
        return;
    };
    let out = data_dir().join(format!("desktop_{stem}.jpg"));
    if !out.exists() {
        let status = hidden(tool("ffmpeg"))
            .args(["-y", "-v", "error", "-ss", "3", "-i"])
            .arg(video)
            .args(["-frames:v", "1", "-q:v", "2"])
            .arg(&out)
            .status();
        if let Err(e) = status {
            log(format!("кадр для рабочего стола не получился: {e}"));
            return;
        }
    }
    desktop::set_static_wallpaper(&out);
}

fn run() {
    let job = Job::new();
    let mut players: Vec<Player> = Vec::new();
    let mut video: Option<PathBuf> = None;
    let mut mons: Vec<[i32; 4]> = Vec::new();
    let mut cfg = Config::default();
    let mut cfg_mtime: Option<Option<SystemTime>> = None;
    let (mut host, mut below): (HWND, HWND) = (null_mut(), null_mut());
    let mut last_host_check = Instant::now();
    let mut last_fs = None;

    loop {
        // 1. настройки
        let mtime = std::fs::metadata(data_dir().join("config.json"))
            .and_then(|m| m.modified())
            .ok();
        if cfg_mtime != Some(mtime) {
            if let Some(new) = Config::read() {
                (cfg_mtime, cfg) = (Some(mtime), new);
            }
        }
        let Some(want) = video_in(&data_dir().join("videos"), cfg.current.as_deref()) else {
            log("обои выключены — движок завершается");
            break;
        };
        let now_mons = desktop::monitors();

        // 2. смена ролика без перезапуска плееров
        if video.as_ref() != Some(&want) {
            let picture = want.clone();
            std::thread::spawn(move || desktop_picture(&picture));
            if !players.is_empty()
                && now_mons == mons
                && players.iter_mut().all(|p| p.alive())
                && players.iter_mut().all(|p| p.load(&want))
            {
                video = Some(want.clone());
            }
        }

        // 3. рабочий стол (заново — раз в 5 с и после перезапуска Проводника)
        if !desktop::exists(host) || last_host_check.elapsed() > Duration::from_secs(5) {
            (host, below) = desktop::desktop_host();
            last_host_check = Instant::now();
            let ours: Vec<HWND> = players.iter().map(|p| p.hwnd).collect();
            if desktop::foreign_wallpaper(host, &ours) {
                close_lively();
            }
        }
        let restart = players.iter().any(|p| !p.attach(host, below));
        if video.as_ref() != Some(&want) || now_mons != mons || restart || players.iter_mut().any(|p| !p.alive()) {
            players.clear(); // Drop закрывает mpv и окно
            (video, mons) = (Some(want.clone()), now_mons);
            for (i, &m) in mons.iter().enumerate() {
                match Player::start(i, want.clone(), m, cfg.volume, &job, host, below) {
                    Ok(p) => players.push(p),
                    Err(e) => log(format!("ошибка: mpv не запустился: {e}")),
                }
            }
            if players.len() < mons.len() {
                video = None; // повторим на следующем шаге
                desktop::pump(Duration::from_secs(1));
            }
        }

        // 4. звук и пауза
        let (mut fg, fg_pid) = desktop::foreground();
        if fg_pid == std::process::id() || players.iter().any(|p| p.pid() == fg_pid) {
            fg = null_mut(); // окно наших же обоев — это тот же рабочий стол
        }
        let on_desktop = desktop::is_desktop(fg);
        let fs = desktop::fullscreen_monitor(fg, &mons);
        if fs != last_fs {
            log(match fs {
                Some(i) => format!("полноэкранное окно: {} на мониторе {i}", desktop::class_of(fg)),
                None => "полноэкранное окно: нет".into(),
            });
            last_fs = fs;
        }
        for p in &mut players {
            if p.idx == 0 {
                p.set_volume(cfg.volume);
                p.set_mute(!(cfg.sound && (cfg.audio_everywhere || on_desktop)));
            }
            p.set_pause(fs == Some(p.idx) && !(cfg.sound && cfg.audio_everywhere && p.idx == 0));
        }
        desktop::pump(Duration::from_millis(500));
    }
}

fn main() {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let name = desktop::wide(MUTEX_NAME);
    let (mutex, already) = unsafe {
        let m = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        (m, GetLastError() == ERROR_ALREADY_EXISTS)
    };
    if already {
        return; // движок уже работает
    }
    log(format!("движок запущен, pid {}", std::process::id()));
    close_lively();
    run();
    desktop::refresh_desktop();
    unsafe { CloseHandle(mutex) };
    log("движок остановлен");
}
