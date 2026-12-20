//! Всё, что касается окон рабочего стола (Win32).

use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const HOST_CLASS: &str = "MimiWallpaperHost";
const SHELL_CLASSES: [&str; 6] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "SHELLDLL_DefView",
    "",
];
const DESKTOP_CLASSES: [&str; 3] = ["Progman", "WorkerW", "SHELLDLL_DefView"];

pub fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

pub fn class_of(h: HWND) -> String {
    let mut buf = [0u16; 256];
    let n = unsafe { GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

pub fn exists(h: HWND) -> bool {
    !h.is_null() && unsafe { IsWindow(h) } != 0
}

/// Следующее дочернее окно `parent` после `after` (при необходимости — только класса `class`).
fn find(parent: HWND, after: HWND, class: Option<&str>) -> HWND {
    let class = class.map(wide);
    unsafe { FindWindowExW(parent, after, class.as_ref().map_or(null(), |c| c.as_ptr()), null()) }
}

/// Дочерние окна сверху вниз (по порядку наложения).
fn children(host: HWND) -> Vec<HWND> {
    let mut out = Vec::new();
    let mut c = find(host, null_mut(), None);
    while !c.is_null() {
        out.push(c);
        c = find(host, c, None);
    }
    out
}

unsafe extern "system" fn collect_monitor(mon: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    let out = &mut *(data as *mut Vec<(bool, [i32; 4])>);
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(mon, &mut mi) != 0 {
        let r = mi.rcMonitor;
        out.push((mi.dwFlags & 1 != 0, [r.left, r.top, r.right, r.bottom]));
    }
    1
}

/// Прямоугольники мониторов (основной — первым).
pub fn monitors() -> Vec<[i32; 4]> {
    let mut out: Vec<(bool, [i32; 4])> = Vec::new();
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(collect_monitor), &mut out as *mut _ as LPARAM) };
    out.sort_by_key(|m| !m.0);
    out.into_iter().map(|m| m.1).collect()
}

/// Окно, в которое встраиваются обои, и окно, под которым они должны лежать (ярлыки).
pub fn desktop_host() -> (HWND, HWND) {
    let progman = unsafe { FindWindowW(wide("Progman").as_ptr(), null()) };
    let mut res = 0usize;
    // просим Проводник создать слой WorkerW между ярлыками и картинкой рабочего стола
    unsafe {
        SendMessageTimeoutW(progman, 0x052C, 0xD, 0x1, SMTO_NORMAL, 1000, &mut res);
        SendMessageTimeoutW(progman, 0x052C, 0, 0, SMTO_NORMAL, 1000, &mut res);
    }
    let defview = find(progman, null_mut(), Some("SHELLDLL_DefView"));
    if !defview.is_null() {
        // Windows 11 24H2+: ярлыки и WorkerW — дочерние окна Progman
        return (progman, defview);
    }
    // старая схема: обои — в WorkerW, следующий за тем, где лежат ярлыки
    let mut w = find(null_mut(), null_mut(), Some("WorkerW"));
    while !w.is_null() {
        if !find(w, null_mut(), Some("SHELLDLL_DefView")).is_null() {
            let next = find(null_mut(), w, Some("WorkerW"));
            return (if next.is_null() { progman } else { next }, null_mut());
        }
        w = find(null_mut(), w, Some("WorkerW"));
    }
    (progman, null_mut())
}

/// Видео поверх ярлыков или под слоем WorkerW.
fn misplaced(host: HWND, hwnd: HWND, below: HWND) -> bool {
    let order = children(host);
    let Some(pos) = order.iter().position(|&c| c == hwnd) else {
        return false;
    };
    let above = &order[..pos];
    (!below.is_null() && !above.contains(&below)) || above.iter().any(|&c| class_of(c) == "WorkerW")
}

fn place_under(hwnd: HWND, below: HWND) {
    // below == null — это HWND_TOP
    unsafe { SetWindowPos(hwnd, below, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOMOVE) };
}

/// false — рабочий стол пересоздан (перезапуск Проводника), плеер надо запустить заново.
pub fn keep_attached(hwnd: HWND, parent: HWND, host: HWND, below: HWND) -> bool {
    if host != parent || unsafe { GetParent(hwnd) } != host {
        return false;
    }
    if misplaced(host, hwnd, below) {
        place_under(hwnd, below);
        crate::config::log("видео возвращено под ярлыки");
    }
    true
}

/// Окно-подложка для видео внутри рабочего стола: не видно на панели задач и в Alt+Tab.
pub fn create_host(parent: HWND, below: HWND, mon: [i32; 4]) -> HWND {
    let class = wide(HOST_CLASS);
    let title = wide("Mimi Wallpaper");
    unsafe {
        let hinst = GetModuleHandleW(null());
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(DefWindowProcW);
        wc.hInstance = hinst;
        wc.hbrBackground = GetStockObject(BLACK_BRUSH);
        wc.lpszClassName = class.as_ptr();
        RegisterClassExW(&wc); // повторная регистрация просто вернёт ошибку
        let mut pt = [POINT { x: mon[0], y: mon[1] }, POINT { x: mon[2], y: mon[3] }];
        MapWindowPoints(null_mut(), parent, pt.as_mut_ptr(), 2);
        let h = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            class.as_ptr(),
            title.as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            pt[0].x,
            pt[0].y,
            pt[1].x - pt[0].x,
            pt[1].y - pt[0].y,
            parent,
            null_mut(),
            hinst,
            null(),
        );
        if !h.is_null() {
            place_under(h, below);
        }
        h
    }
}

/// Встроил ли кто-то ещё (Lively) своё окно в рабочий стол.
pub fn foreign_wallpaper(host: HWND, ours: &[HWND]) -> bool {
    children(host)
        .into_iter()
        .any(|c| !["SHELLDLL_DefView", "WorkerW", HOST_CLASS].contains(&class_of(c).as_str()) && !ours.contains(&c))
}

fn covers(window: [i32; 4], mon: [i32; 4]) -> bool {
    window[0] <= mon[0] && window[1] <= mon[1] && window[2] >= mon[2] && window[3] >= mon[3]
}

/// Индекс монитора, целиком закрытого полноэкранным окном.
pub fn fullscreen_monitor(fg: HWND, mons: &[[i32; 4]]) -> Option<usize> {
    if fg.is_null() || SHELL_CLASSES.contains(&class_of(fg).as_str()) {
        return None;
    }
    let mut r: RECT = unsafe { std::mem::zeroed() };
    unsafe {
        // развёрнутое окно с заголовком — не полноэкранный режим
        if IsZoomed(fg) != 0 || GetWindowLongPtrW(fg, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION {
            return None;
        }
        if GetWindowRect(fg, &mut r) == 0 {
            return None;
        }
    }
    mons.iter().position(|&m| covers([r.left, r.top, r.right, r.bottom], m))
}

/// Активное окно и id его процесса.
pub fn foreground() -> (HWND, u32) {
    let mut pid = 0;
    unsafe {
        let fg = GetForegroundWindow();
        GetWindowThreadProcessId(fg, &mut pid);
        (fg, pid)
    }
}

pub fn is_desktop(fg: HWND) -> bool {
    fg.is_null() || DESKTOP_CLASSES.contains(&class_of(fg).as_str())
}

pub fn set_static_wallpaper(image: &Path) {
    if image.exists() {
        let mut buf = wide(image);
        unsafe {
            SystemParametersInfoW(
                SPI_SETDESKWALLPAPER,
                0,
                buf.as_mut_ptr().cast(),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            )
        };
    }
}

/// После остановки обоев перерисовать обычную картинку рабочего стола.
pub fn refresh_desktop() {
    let mut buf = [0u16; 520];
    unsafe {
        SystemParametersInfoW(SPI_GETDESKWALLPAPER, buf.len() as u32, buf.as_mut_ptr().cast(), 0);
        SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, buf.as_mut_ptr().cast(), SPIF_SENDCHANGE);
    }
}

/// Ждать, обрабатывая сообщения своих окон (они живут внутри Проводника — без этого он бы подвисал).
pub fn pump(duration: Duration) {
    let end = Instant::now() + duration;
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        loop {
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let Some(left) = end.checked_duration_since(Instant::now()) else {
                return;
            };
            MsgWaitForMultipleObjects(0, null(), 0, left.as_millis() as u32, QS_ALLINPUT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::covers;

    #[test]
    fn window_must_cover_the_whole_monitor() {
        let mon = [0, 0, 1920, 1080];
        assert!(covers([0, 0, 1920, 1080], mon));
        assert!(covers([-8, -8, 1928, 1088], mon));
        assert!(!covers([0, 0, 1920, 1040], mon));
    }
}
