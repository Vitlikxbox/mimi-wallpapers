//! Общее для тестов: отдельная папка вместо %LOCALAPPDATA% и запуск движка в ней.

#![allow(dead_code)] // каждый файл тестов использует только часть

use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Мьютекс движка один на пользователя, поэтому тесты идут по очереди.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

pub struct Sandbox {
    root: PathBuf,
    _lock: MutexGuard<'static, ()>,
}

impl Sandbox {
    pub fn new(name: &str) -> Sandbox {
        let lock = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let root = std::env::temp_dir().join(format!("mimi-{name}-{}", std::process::id()));
        std::fs::create_dir_all(root.join("MimiWallpapers").join("videos")).unwrap();
        Sandbox { root, _lock: lock }
    }

    pub fn data(&self) -> PathBuf {
        self.root.join("MimiWallpapers")
    }

    pub fn config(&self, text: &str) {
        // как лаунчер: сначала во временный файл, потом переименовать
        let tmp = self.data().join("config.json.tmp");
        std::fs::write(&tmp, text).unwrap();
        std::fs::rename(tmp, self.data().join("config.json")).unwrap();
    }

    pub fn log(&self) -> String {
        std::fs::read_to_string(self.data().join("engine.log")).unwrap_or_default()
    }

    pub fn engine(&self) -> Engine {
        let child = Command::new(env!("CARGO_BIN_EXE_mimi-engine"))
            .env("LOCALAPPDATA", &self.root)
            .spawn();
        Engine(child.expect("движок не запустился"))
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Движок, который не переживёт тест, даже если тест упал.
pub struct Engine(pub Child);

impl Engine {
    pub fn exited(&mut self) -> bool {
        wait(Duration::from_secs(10), || matches!(self.0.try_wait(), Ok(Some(_))))
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn wait(timeout: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + timeout;
    while Instant::now() < end {
        if condition() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    false
}
