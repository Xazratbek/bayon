//! Windows itself.

use std::cell::RefCell;
use std::os::windows::process::CommandExt;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

use crate::dictation::Msg;
use crate::trigger::{Event, Key};

/// Marks the key presses that are ours, so that the hook does not take them for the user's.
const OURS: usize = 0x0042_4159;
/// No key has this code: pressed together with Alt it keeps the menu closed.
const NO_KEY: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);
/// Windows adds a left Ctrl of its own to AltGr, with this scan code.
const ALTGR_CTRL: u32 = 0x21D;

/// The key that starts dictation, for the hook.
static KEY: AtomicU32 = AtomicU32::new(VK_RCONTROL.0 as u32);
static RECORDING: AtomicBool = AtomicBool::new(false);

fn code(key: Key) -> VIRTUAL_KEY {
    match key {
        Key::RightCtrl => VK_RCONTROL,
        Key::RightAlt => VK_RMENU,
        Key::F9 => VK_F9,
    }
}

/// False when Bayon is running already.
pub fn only_one() -> bool {
    unsafe {
        // kept until the process ends
        let mutex = CreateMutexW(None, false, w!("Local\\uz.bayon.app"));
        mutex.is_ok() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}

// MARK: keys

struct Hook {
    messages: Sender<Msg>,
    /// The dictation key is down.
    down: bool,
    /// The press of Escape was ours, so its release is too.
    escape: bool,
}

thread_local! {
    static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
}

pub fn listen_for(key: Key) {
    KEY.store(code(key).0 as u32, Ordering::Relaxed);
}

/// While recording, the dictation key and Escape do not reach the window in front.
pub fn set_recording(on: bool) {
    RECORDING.store(on, Ordering::Relaxed);
}

/// Hears every key and click from a thread of its own: Windows drops a hook that answers late.
pub fn watch_keys(messages: Sender<Msg>) {
    std::thread::spawn(move || {
        HOOK.set(Some(Hook {
            messages,
            down: false,
            escape: false,
        }));
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
            let module = GetModuleHandleW(None).ok().map(|m| HINSTANCE(m.0));
            let keys = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), module, 0);
            let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), module, 0);
            crate::log(&format!("hooks: {} {}", keys.is_ok(), mouse.is_ok()));
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {}
        }
    });
}

unsafe extern "system" fn on_key(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if n == HC_ACTION as i32 {
        let k = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
        let up = k.flags.contains(LLKHF_UP);
        if k.dwExtraInfo != OURS && k.scanCode != ALTGR_CTRL && hear(k.vkCode, up) {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, n, w, l) }
}

/// Whether the key stops here.
fn hear(vk: u32, up: bool) -> bool {
    let recording = RECORDING.load(Ordering::Relaxed);
    HOOK.with_borrow_mut(|hook| {
        let Some(h) = hook else { return false };
        let send = |e| {
            let _ = h.messages.send(Msg::Key(e, Instant::now()));
        };
        if vk == KEY.load(Ordering::Relaxed) {
            // held keys repeat
            if up || !h.down {
                send(if up { Event::Up } else { Event::Down });
            }
            h.down = !up;
            // F9 is only ours; Ctrl and Alt still make shortcuts. The release always passes, or the key would stay down.
            return vk == VK_F9.0 as u32 || (recording && !up);
        }
        if vk == VK_ESCAPE.0 as u32 {
            if up {
                return std::mem::take(&mut h.escape);
            }
            send(Event::Escape);
            h.escape = recording;
            return recording;
        }
        if !up {
            send(Event::OtherKey);
        }
        false
    })
}

unsafe extern "system" fn on_mouse(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if n == HC_ACTION as i32
        && RECORDING.load(Ordering::Relaxed)
        && matches!(w.0 as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN)
    {
        let at = unsafe { &*(l.0 as *const MSLLHOOKSTRUCT) }.pt;
        // a click on our own stop button is not the user going on by hand
        let mut process = 0;
        unsafe { GetWindowThreadProcessId(WindowFromPoint(at), Some(&mut process)) };
        if process != std::process::id() {
            HOOK.with_borrow(|hook| {
                if let Some(h) = hook {
                    let _ = h.messages.send(Msg::Key(Event::Click, Instant::now()));
                }
            });
        }
    }
    unsafe { CallNextHookEx(None, n, w, l) }
}

// MARK: typing

fn press(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: OURS,
            },
        },
    }
}

fn send(inputs: &[INPUT]) {
    let sent = unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        crate::log(&format!("keys: {sent} of {} were taken", inputs.len()));
    }
}

/// Pressed while Alt is down: the window in front does not take Alt alone for its menu.
pub fn hide_alt() {
    send(&[
        press(NO_KEY, 0, KEYBD_EVENT_FLAGS(0)),
        press(NO_KEY, 0, KEYEVENTF_KEYUP),
    ]);
}

/// Releases the held key for the other windows.
pub fn let_go(key: Key) {
    if key != Key::F9 {
        send(&[press(code(key), 0, KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY)]);
    }
}

/// Erases `erase` characters before the cursor and types `text`, whatever the keyboard layout is.
pub fn type_text(erase: usize, text: &str) {
    let mut inputs = Vec::new();
    for _ in 0..erase {
        inputs.push(press(VK_BACK, 0, KEYBD_EVENT_FLAGS(0)));
        inputs.push(press(VK_BACK, 0, KEYEVENTF_KEYUP));
    }
    for unit in text.encode_utf16() {
        inputs.push(press(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE));
        inputs.push(press(
            VIRTUAL_KEY(0),
            unit,
            KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
        ));
    }
    // some windows lose keys that come all at once
    for part in inputs.chunks(60) {
        send(part);
        std::thread::sleep(Duration::from_millis(4));
    }
}

/// Text to the clipboard.
pub fn copy(text: &str) {
    const UNICODE: u32 = 13;
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        // another program may hold it for a moment
        for _ in 0..10 {
            if OpenClipboard(None).is_ok() {
                let done = EmptyClipboard()
                    .and_then(|()| GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2))
                    .and_then(|memory| {
                        let to = GlobalLock(memory) as *mut u16;
                        std::ptr::copy_nonoverlapping(wide.as_ptr(), to, wide.len());
                        let _ = GlobalUnlock(memory);
                        SetClipboardData(UNICODE, Some(HANDLE(memory.0)))
                    });
                let _ = CloseClipboard();
                if let Err(e) = done {
                    crate::log(&format!("clipboard: {e}"));
                }
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    crate::log("clipboard: busy");
}

// MARK: windows

/// The window in front.
pub fn front() -> isize {
    unsafe { GetForegroundWindow() }.0 as isize
}

/// Gives the keyboard back to `window`.
pub fn bring_back(window: isize) {
    let window = HWND(window as *mut _);
    unsafe {
        let _ = SetForegroundWindow(window);
        for _ in 0..25 {
            if GetForegroundWindow() == window {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    // the field inside gets the keyboard a little later than the window
    std::thread::sleep(Duration::from_millis(60));
}

/// A short sound: listening.
pub fn tick() {
    unsafe {
        let _ = PlaySoundW(
            w!("SystemAsterisk"),
            None,
            SND_ALIAS | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

fn handle(window: &slint::Window) -> Option<HWND> {
    let handle = window.window_handle();
    match handle.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// Shows the overlay at the top of the screen that has the window in front. It takes the keyboard only for the box.
pub fn show_overlay(window: &slint::Window, keyboard: bool) {
    let Some(h) = handle(window) else { return };
    unsafe {
        let mut style =
            GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 | WS_EX_TOOLWINDOW.0 | WS_EX_TOPMOST.0;
        style &= !WS_EX_APPWINDOW.0;
        if keyboard {
            style &= !WS_EX_NOACTIVATE.0;
        } else {
            style |= WS_EX_NOACTIVATE.0;
        }
        SetWindowLongPtrW(h, GWL_EXSTYLE, style as isize);
        // Windows 11: round corners and a shadow
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            h,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const round).cast(),
            size_of_val(&round) as u32,
        );
        let screen = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mut own = RECT::default();
        if GetMonitorInfoW(screen, &mut info).as_bool() && GetWindowRect(h, &mut own).is_ok() {
            let area = info.rcWork;
            let x = area.left + (area.right - area.left - (own.right - own.left)) / 2;
            let y = area.top + (area.bottom - area.top) / 60;
            let mut flags = SWP_NOSIZE | SWP_SHOWWINDOW;
            if !keyboard {
                flags |= SWP_NOACTIVATE;
            }
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, 0, 0, flags);
        }
    }
    if keyboard {
        focus(window);
    }
}

pub fn hide_overlay(window: &slint::Window) {
    if let Some(h) = handle(window) {
        unsafe {
            let _ = ShowWindow(h, SW_HIDE);
        }
    }
}

/// Brings one of our windows to the front with the keyboard.
pub fn focus(window: &slint::Window) {
    let Some(h) = handle(window) else { return };
    unsafe {
        // Windows gives the front only to the process that had the last key press; ours counts
        hide_alt();
        let _ = SetForegroundWindow(h);
        let _ = SetFocus(Some(h));
    }
}

/// A page in the browser, or a page of the Windows settings.
pub fn open(target: &str) {
    const NO_WINDOW: u32 = 0x0800_0000;
    let _ = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", target])
        .creation_flags(NO_WINDOW)
        .spawn();
}

// MARK: starting with Windows

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

pub fn starts_with_windows() -> bool {
    windows_registry::CURRENT_USER
        .open(RUN)
        .and_then(|k| k.get_string("Bayon"))
        .is_ok()
}

pub fn start_with_windows(on: bool) {
    let done = windows_registry::CURRENT_USER.create(RUN).and_then(|k| {
        if on {
            let exe = std::env::current_exe().unwrap_or_default();
            k.set_string("Bayon", format!("\"{}\"", exe.display()))
        } else {
            k.remove_value("Bayon")
        }
    });
    if let Err(e) = done {
        crate::log(&format!("autostart: {e}"));
    }
}

/// The version of the newest release on GitHub. Nothing but the request itself is sent.
pub fn newest_release() -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Release {
        tag_name: String,
    }
    use ureq::tls::{TlsConfig, TlsProvider};
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .build(),
        )
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let text = agent
        .get("https://api.github.com/repos/Xazratbek/bayon/releases/latest")
        .header("User-Agent", "Bayon")
        .call()
        .and_then(|mut r| r.body_mut().read_to_string());
    match text {
        Ok(t) => serde_json::from_str::<Release>(&t)
            .ok()
            .map(|r| r.tag_name.trim_start_matches('v').to_string()),
        Err(e) => {
            crate::log(&format!("updates: {e}"));
            None
        }
    }
}
