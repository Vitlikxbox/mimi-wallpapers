//! Запуск и завершение движка. mpv не нужен.
//! Внимание: как и сам движок, тест закрывает Lively Wallpaper, а запущенный движок нужно выключить.

mod common;

use common::Sandbox;
use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{CreateMutexW, OpenMutexW};

fn mutex_name() -> Vec<u16> {
    "Local\\MimiWallpapersEngine".encode_utf16().chain(Some(0)).collect()
}

fn assert_no_engine_running() {
    let h = unsafe { OpenMutexW(0x0010_0000, 0, mutex_name().as_ptr()) };
    assert!(h.is_null(), "уже работает движок обоев — выключите его перед тестами");
}

fn exits_when_off(name: &str, config: Option<&str>) {
    let sandbox = Sandbox::new(name);
    assert_no_engine_running();
    if let Some(text) = config {
        sandbox.config(text);
    }
    let mut engine = sandbox.engine();
    assert!(engine.exited(), "движок не завершился");
    let log = sandbox.log();
    assert!(log.contains("движок запущен"), "{log}");
    assert!(log.contains("обои выключены"), "{log}");
    assert!(log.contains("движок остановлен"), "{log}");
}

#[test]
fn exits_without_config() {
    exits_when_off("no-config", None);
}

#[test]
fn exits_when_current_is_null() {
    exits_when_off("null-current", Some(r#"{"current": null}"#));
}

#[test]
fn exits_when_video_file_is_missing() {
    exits_when_off("no-video", Some(r#"{"current": "nope"}"#));
}

#[test]
fn second_instance_quits_immediately() {
    let sandbox = Sandbox::new("second");
    assert_no_engine_running();
    // тест сам играет роль первого экземпляра
    let first = unsafe { CreateMutexW(std::ptr::null(), 0, mutex_name().as_ptr()) };
    assert!(!first.is_null());
    let mut engine = sandbox.engine();
    let exited = engine.exited();
    unsafe { CloseHandle(first) };
    assert!(exited);
    assert_eq!(sandbox.log(), "", "второй экземпляр не должен ничего делать");
}
