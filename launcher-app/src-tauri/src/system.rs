//! Windows: запуск движка, автозапуск, экран блокировки.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::OpenMutexW;

use crate::core::{app_dir, hidden, sandboxed, NO_WINDOW};

const DETACHED_PROCESS: u32 = 0x0000_0008;
const MUTEX_NAME: &str = "Local\\MimiWallpapersEngine";

/// mimi-engine.exe рядом с программой, а при разработке — собранный в engine/target.
pub fn engine_path() -> Option<PathBuf> {
    let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("engine")
        .join("target");
    [
        app_dir(),
        app_dir().join("tools"),
        dev.join("release"),
        dev.join("debug"),
    ]
    .into_iter()
    .map(|d| d.join("mimi-engine.exe"))
    .find(|p| p.is_file())
}

pub fn engine_running() -> bool {
    let name: Vec<u16> = MUTEX_NAME.encode_utf16().chain(Some(0)).collect();
    // SAFETY: имя оканчивается нулём; дескриптор сразу закрывается
    unsafe {
        let h = OpenMutexW(0x0010_0000, 0, name.as_ptr()); // SYNCHRONIZE
        if h.is_null() {
            return false;
        }
        CloseHandle(h);
        true
    }
}

pub fn start_engine() -> Result<(), String> {
    if sandboxed() || engine_running() {
        return Ok(());
    }
    let exe = engine_path().ok_or("no_engine")?;
    std::process::Command::new(&exe)
        .current_dir(exe.parent().unwrap_or(&app_dir()))
        .creation_flags(NO_WINDOW | DETACHED_PROCESS) // живёт и после закрытия лаунчера
        .spawn()
        .map(drop)
        .map_err(|e| e.to_string())
}

fn startup_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
        .join(r"Microsoft\Windows\Start Menu\Programs\Startup")
}

fn ps_quote(s: &str) -> String {
    s.replace('\'', "''")
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    if sandboxed() {
        return Ok(());
    }
    let lnk = startup_dir().join("Mimi Wallpapers.lnk");
    let _ = std::fs::remove_file(startup_dir().join("Живые обои Mimi.lnk")); // ярлык из самой первой версии
    if !enabled {
        let _ = std::fs::remove_file(&lnk);
        return Ok(());
    }
    let exe = engine_path().ok_or("no_engine")?;
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.Save()",
        ps_quote(&lnk.to_string_lossy()),
        ps_quote(&exe.to_string_lossy()),
        ps_quote(&exe.parent().unwrap_or(&app_dir()).to_string_lossy())
    );
    let out = hidden("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .map_err(|e| e.to_string())?;
    out.status
        .success()
        .then_some(())
        .ok_or_else(|| String::from_utf8_lossy(&out.stderr).into_owned())
}

const LOCK_PS: &str = r#"
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTask = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Await($op, $type) { $t = $asTask.MakeGenericMethod($type).Invoke($null, @($op)); $t.Wait(-1) | Out-Null; $t.Result }
function AwaitAction($op) { $m = [System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncAction' } | Select-Object -First 1; $m.Invoke($null, @($op)).Wait(-1) | Out-Null }
[Windows.Storage.StorageFile, Windows.Storage, ContentType = WindowsRuntime] | Out-Null
[Windows.System.UserProfile.LockScreen, Windows.System.UserProfile, ContentType = WindowsRuntime] | Out-Null
$file = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync('{path}')) ([Windows.Storage.StorageFile])
AwaitAction ([Windows.System.UserProfile.LockScreen]::SetImageFileAsync($file))
'OK'
"#;

pub fn set_lockscreen(image: &std::path::Path) -> Result<(), String> {
    if sandboxed() {
        return Ok(());
    }
    let script = LOCK_PS.replace("{path}", &ps_quote(&image.to_string_lossy()));
    let out = hidden("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .output()
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    if stdout.contains("OK") {
        Ok(())
    } else {
        let tail: String = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr))
            .chars()
            .rev()
            .take(200)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        Err(tail)
    }
}

#[cfg(test)]
mod tests {
    use super::ps_quote;

    #[test]
    fn single_quotes_are_doubled_for_powershell() {
        assert_eq!(
            ps_quote("C:\\Users\\O'Brien\\a.png"),
            "C:\\Users\\O''Brien\\a.png"
        );
    }
}
