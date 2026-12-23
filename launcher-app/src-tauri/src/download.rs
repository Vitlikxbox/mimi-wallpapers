//! Скачивание ролика: yt-dlp → обрезка титров → превью (то же, что dl_args/trim_credits/preview_args в Python).

use std::io::{BufRead, BufReader};
use std::process::Stdio;
use std::time::Duration;

use serde::Serialize;
use tauri::window::{ProgressBarState, ProgressBarStatus};
use tauri::{AppHandle, Emitter, Manager};

use crate::core::{hidden, preview_path, tool, video_dir, video_path, Item};

#[derive(Serialize, Clone)]
pub struct Progress {
    pub id: String,
    /// dl_video | dl_audio | dl_merge | dl_preview — ключ подписи в i18n
    pub stage: &'static str,
    /// 0..100, только растёт
    pub pct: f64,
    pub done: bool,
    pub ok: bool,
}

/// Этапы и их доли общей полосы: видео → звук → склейка → превью.
fn range(stage: &str) -> (f64, f64) {
    match stage {
        "dl_video" => (0.0, 80.0),
        "dl_audio" => (80.0, 92.0),
        "dl_merge" => (92.0, 96.0),
        _ => (96.0, 100.0),
    }
}

pub fn dl_args(id: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "-f",
        "bv*+ba/b",
        "-S",
        "res,fps,vbr",
        "--merge-output-format",
        "mkv",
        "--no-playlist",
        "--newline",
        "-o",
    ]
    .map(String::from)
    .into();
    args.push(
        video_dir()
            .join(format!("{id}.%(ext)s"))
            .to_string_lossy()
            .into_owned(),
    );
    let ffmpeg = tool("ffmpeg");
    if ffmpeg.is_absolute() {
        if let Some(dir) = ffmpeg.parent() {
            args.extend([
                "--ffmpeg-location".into(),
                dir.to_string_lossy().into_owned(),
            ]);
        }
    }
    args.push(format!("https://www.youtube.com/watch?v={id}"));
    args
}

pub fn preview_args(src: &str, dst: &str) -> Vec<String> {
    [
        "-y",
        "-v",
        "error",
        "-i",
        src,
        "-an",
        "-vf",
        "scale=-2:720",
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
        "-crf",
        "26",
        dst,
    ]
    .map(String::from)
    .into()
}

/// Процент из строки вида «[download]  42.3% of …».
pub fn parse_percent(line: &str) -> Option<f64> {
    let rest = line.trim_start().strip_prefix("[download]")?.trim_start();
    let end = rest.find('%')?;
    rest[..end].trim().parse().ok()
}

struct Tracker {
    app: AppHandle,
    id: String,
    best: f64,
}

impl Tracker {
    /// Прогресс на кнопке в панели задач Windows (ITaskbarList3 через Tauri): виден и при свёрнутом окне.
    fn taskbar(&self, status: ProgressBarStatus, pct: f64) {
        if let Some(w) = self.app.get_webview_window("main") {
            let state = ProgressBarState {
                status: Some(status),
                progress: Some(pct.round() as u64),
            };
            match w.set_progress_bar(state) {
                Ok(()) if std::env::var_os("MIMI_TRACE").is_some() => {
                    eprintln!("taskbar ok {status:?} {pct:.0}")
                }
                Err(e) => eprintln!("taskbar error: {e}"),
                Ok(()) => {}
            }
        }
    }

    fn emit(&mut self, stage: &'static str, frac: f64) {
        let (lo, hi) = range(stage);
        self.best = self.best.max(lo + (hi - lo) * frac.clamp(0.0, 1.0));
        self.taskbar(ProgressBarStatus::Normal, self.best);
        let _ = self.app.emit(
            "download",
            Progress {
                id: self.id.clone(),
                stage,
                pct: self.best,
                done: false,
                ok: false,
            },
        );
    }

    fn finish(&self, ok: bool) {
        let stage = if ok { "dl_preview" } else { "dl_video" };
        if ok {
            self.taskbar(ProgressBarStatus::None, 0.0);
        } else {
            self.taskbar(ProgressBarStatus::Error, self.best.max(100.0));
            let app = self.app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(3)); // красная полоса на 3 с, затем сброс
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.set_progress_bar(ProgressBarState {
                        status: Some(ProgressBarStatus::None),
                        progress: None,
                    });
                }
            });
        }
        let _ = self.app.emit(
            "download",
            Progress {
                id: self.id.clone(),
                stage,
                pct: if ok { 100.0 } else { self.best },
                done: true,
                ok,
            },
        );
    }
}

/// Отрезает длинные титры без перекодирования: качество и звук не меняются.
fn trim_credits(path: &std::path::Path, end: Option<f64>) {
    let Some(end) = end.filter(|e| *e > 0.0) else {
        return;
    };
    let tmp = path.with_extension("trim.mkv");
    let _ = hidden(tool("ffmpeg"))
        .args(["-y", "-v", "error", "-i"])
        .arg(path)
        .args(["-t", &end.to_string(), "-map", "0", "-c", "copy"])
        .arg(&tmp)
        .output();
    if std::fs::metadata(&tmp).is_ok_and(|m| m.len() > 0) {
        let _ = std::fs::rename(&tmp, path);
    } else {
        let _ = std::fs::remove_file(&tmp);
    }
}

pub fn run(app: AppHandle, item: Item) {
    let mut t = Tracker {
        app,
        id: item.id.clone(),
        best: 0.0,
    };
    let _ = std::fs::create_dir_all(video_dir());
    t.emit("dl_video", 0.0);
    let child = hidden(tool("yt-dlp"))
        .args(dl_args(&item.id))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let Ok(mut child) = child else {
        return t.finish(false);
    };
    if let Some(err) = child.stderr.take() {
        std::thread::spawn(move || BufReader::new(err).lines().for_each(drop)); // чтобы канал не переполнился
    }
    let (mut stage, mut destinations) = ("dl_video", 0);
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if line.contains("Destination:") {
                destinations += 1;
                if destinations >= 2 {
                    stage = "dl_audio";
                    t.emit(stage, 0.0);
                }
            } else if line.contains("[Merger]") || line.contains("Merging formats") {
                stage = "dl_merge";
                t.emit(stage, 0.2);
            } else if let Some(p) = parse_percent(&line) {
                if stage == "dl_video" || stage == "dl_audio" {
                    t.emit(stage, p / 100.0);
                }
            }
        }
    }
    let ok = child.wait().is_ok_and(|s| s.success());
    let Some(video) = video_path(&item.id).filter(|_| ok) else {
        return t.finish(false);
    };
    t.emit("dl_merge", 1.0);
    trim_credits(&video, item.end);
    let preview = preview_path(&item.id);
    let encoder = hidden(tool("ffmpeg"))
        .args(preview_args(
            &video.to_string_lossy(),
            &preview.to_string_lossy(),
        ))
        .spawn();
    if let Ok(mut encoder) = encoder {
        let mut frac = 0.05;
        while matches!(encoder.try_wait(), Ok(None)) {
            frac = (frac + 0.03_f64).min(0.9); // ffmpeg не сообщает процент — полоса ползёт сама
            t.emit("dl_preview", frac);
            std::thread::sleep(Duration::from_millis(400));
        }
    }
    t.finish(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_percent_from_ytdlp_lines() {
        assert_eq!(
            parse_percent("[download]  42.3% of   31.20MiB at    2.10MiB/s ETA 00:08"),
            Some(42.3)
        );
        assert_eq!(
            parse_percent("[download] 100% of 31.20MiB in 00:00:14"),
            Some(100.0)
        );
        assert_eq!(parse_percent("[download] Destination: x.f401.mp4"), None);
        assert_eq!(
            parse_percent("[Merger] Merging formats into \"x.mkv\""),
            None
        );
    }

    #[test]
    fn stages_fill_the_bar_without_gaps() {
        assert_eq!(range("dl_video").1, range("dl_audio").0);
        assert_eq!(range("dl_audio").1, range("dl_merge").0);
        assert_eq!(range("dl_merge").1, range("dl_preview").0);
        assert_eq!(range("dl_preview").1, 100.0);
    }

    #[test]
    fn download_args_ask_for_best_quality_of_that_video_only() {
        let args = dl_args("abc12345678");
        assert!(args.windows(2).any(|w| w == ["-S", "res,fps,vbr"]));
        assert!(args.contains(&"--no-playlist".to_string()));
        assert_eq!(
            args.last().unwrap(),
            "https://www.youtube.com/watch?v=abc12345678"
        );
    }

    #[test]
    fn preview_is_silent_720p() {
        let args = preview_args("in.mkv", "out.mp4");
        assert!(args.contains(&"-an".to_string()) && args.contains(&"scale=-2:720".to_string()));
    }

    fn duration(path: &std::path::Path) -> f64 {
        let out = hidden(tool("ffprobe"))
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration",
                "-of",
                "csv=p=0",
            ])
            .arg(path)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().parse().unwrap()
    }

    #[test]
    fn trim_credits_cuts_the_tail_without_reencoding() {
        if !crate::core::tool_found("ffmpeg") || !crate::core::tool_found("ffprobe") {
            return; // нет ffmpeg — нечего проверять
        }
        let dir = std::env::temp_dir().join(format!("mimi-trim-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let clip = dir.join("clip.mkv");
        let made = hidden(tool("ffmpeg"))
            .args([
                "-y",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=d=6:s=160x90:r=10",
                "-c:v",
                "libx264",
            ])
            .arg(&clip)
            .status()
            .unwrap();
        assert!(made.success());
        assert!((duration(&clip) - 6.0).abs() < 0.3);
        trim_credits(&clip, Some(3.0));
        assert!(
            (duration(&clip) - 3.0).abs() < 0.6,
            "got {}",
            duration(&clip)
        );
        let before = std::fs::metadata(&clip).unwrap().len();
        trim_credits(&clip, None); // sin `end` no se toca
        assert_eq!(std::fs::metadata(&clip).unwrap().len(), before);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
