//! Один mpv на одном мониторе и Job Object, чтобы mpv не пережил движок.

use std::io::Write;
use std::os::windows::io::AsRawHandle;
use std::path::PathBuf;
use std::process::Child;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows_sys::Win32::System::JobObjects::*;
use windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow;

use crate::config::{hidden, log, tool};
use crate::desktop;

pub struct Job(HANDLE);

impl Job {
    pub fn new() -> Job {
        unsafe {
            let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                h,
                JobObjectExtendedLimitInformation,
                (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                std::mem::size_of_val(&info) as u32,
            );
            if ok == 0 {
                log("Job Object не настроен");
            }
            Job(h)
        }
    }

    fn add(&self, child: &Child) {
        if unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle() as HANDLE) } == 0 {
            log("mpv не привязан к Job Object");
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

pub struct Player {
    pub idx: usize,
    pub video: PathBuf,
    pub hwnd: HWND,
    parent: HWND,
    pipe: String,
    proc: Child,
    volume: Option<i64>,
    mute: Option<bool>,
    pause: Option<bool>,
}

impl Player {
    pub fn start(
        idx: usize,
        video: PathBuf,
        mon: [i32; 4],
        volume: i64,
        job: &Job,
        parent: HWND,
        below: HWND,
    ) -> std::io::Result<Player> {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let pipe = format!(r"\\.\pipe\mimi-wallpaper-{}-{idx}-{millis}", std::process::id());
        let hwnd = desktop::create_host(parent, below, mon);
        let mut cmd = hidden(tool("mpv"));
        cmd.arg(&video)
            .arg("--config=no")
            .arg(format!("--wid={}", hwnd as usize))
            .args([
                "--loop-file=inf",
                "--hwdec=auto-safe",
                "--panscan=1.0",
                "--osc=no",
                "--osd-level=0",
            ])
            .args([
                "--input-default-bindings=no",
                "--input-vo-keyboard=no",
                "--input-cursor=no",
            ])
            .args([
                "--cursor-autohide=no",
                "--taskbar-progress=no",
                "--really-quiet",
                "--no-terminal",
            ])
            .arg(format!("--input-ipc-server={pipe}"))
            .args(["--mute=yes", "--audio-display=no"])
            .arg(format!("--volume={volume}"));
        if idx > 0 {
            cmd.arg("--aid=no"); // звук только с основного монитора
        }
        let proc = cmd.spawn().inspect_err(|_| {
            unsafe { DestroyWindow(hwnd) };
        })?;
        job.add(&proc);
        log(format!("mpv {idx} pid {} {} {mon:?}", proc.id(), video.display()));
        Ok(Player {
            idx,
            video,
            hwnd,
            parent,
            pipe,
            proc,
            volume: None,
            mute: Some(true),
            pause: None,
        })
    }

    pub fn pid(&self) -> u32 {
        self.proc.id()
    }

    pub fn alive(&mut self) -> bool {
        matches!(self.proc.try_wait(), Ok(None)) && desktop::exists(self.hwnd)
    }

    pub fn attach(&self, host: HWND, below: HWND) -> bool {
        desktop::keep_attached(self.hwnd, self.parent, host, below)
    }

    fn command(&self, command: Value) -> bool {
        let line = format!("{}\n", json!({ "command": command }));
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.pipe)
            .and_then(|mut p| p.write_all(line.as_bytes()))
            .is_ok()
    }

    /// Сменить ролик в том же окне: без мелькания.
    pub fn load(&mut self, video: &std::path::Path) -> bool {
        let ok = self.command(json!(["loadfile", video.to_string_lossy(), "replace"]));
        if ok {
            self.video = video.to_path_buf();
            log(format!("mpv {} новый ролик {}", self.idx, video.display()));
        }
        ok
    }

    // если mpv ещё не открыл pipe, значение не запоминается — повторим в следующий раз
    pub fn set_volume(&mut self, v: i64) {
        if self.volume != Some(v) && self.command(json!(["set_property", "volume", v])) {
            self.volume = Some(v);
        }
    }

    pub fn set_mute(&mut self, v: bool) {
        if self.mute != Some(v) && self.command(json!(["set_property", "mute", v])) {
            self.mute = Some(v);
        }
    }

    pub fn set_pause(&mut self, v: bool) {
        if self.pause != Some(v) && self.command(json!(["set_property", "pause", v])) {
            self.pause = Some(v);
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.proc.kill();
        let _ = self.proc.wait();
        if desktop::exists(self.hwnd) {
            unsafe { DestroyWindow(self.hwnd) };
        }
    }
}
