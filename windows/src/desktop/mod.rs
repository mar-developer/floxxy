//! A single UI thread owns every HWND and every GDI object. Window procedures
//! queue work for the outer loop, so reentrant messages can't alias the app.
mod audio;
mod display;
mod menu;
mod panels;
#[cfg(feature = "desktop-tests")]
mod profile;
mod session;

use crate::{Engine, interface::*, model::*};
use menu::*;
use panels::Panel;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    env, fs, io,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::DwmFlush, Gdi::*},
        System::{Console::*, LibraryLoader::GetModuleHandleW, Registry::*, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::{PCWSTR, w},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn last(operation: &str) -> Box<dyn std::error::Error> {
    format!("{operation} failed. {}", io::Error::last_os_error()).into()
}
fn check(ok: i32, operation: &str) -> Result<()> {
    if ok == 0 {
        Err(last(operation))
    } else {
        Ok(())
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(null()) }
}

struct Window(HWND);
impl Window {
    fn new(class: PCWSTR, title: &str, style: u32, extended: u32, x: i32, y: i32) -> Result<Self> {
        let h = unsafe {
            CreateWindowExW(
                extended,
                class,
                wide(title).as_ptr(),
                style,
                x,
                y,
                1,
                1,
                null_mut(),
                null_mut(),
                instance(),
                null(),
            )
        };
        check((!h.is_null()) as i32, "CreateWindowExW")?;
        Ok(Self(h))
    }
    fn close(&mut self) {
        if !self.0.is_null() {
            unsafe {
                DestroyWindow(self.0);
            }
            self.0 = null_mut();
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        self.close();
    }
}

#[derive(Default)]
struct Pending {
    events: Events,
    wake: bool,
    refresh: bool,
    messages: Vec<(HWND, u32, WPARAM, LPARAM)>,
}
// Only handled in the explicit --test-output mode.
const HOLD_FRAME: u32 = WM_APP + 2;
const REOPEN: u32 = WM_APP + 3;
thread_local! {
    static QUEUE:RefCell<Pending>=RefCell::default();
    static TASKBAR:u32=unsafe{RegisterWindowMessageW(w!("TaskbarCreated"))};
}
unsafe extern "system" fn procedure(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_INPUT => {
            if let Some((pressed, scroll)) = display::packet(l) {
                QUEUE.with_borrow_mut(|q| {
                    q.events.record(pressed, scroll);
                    // A stationary device can send empty reports. Movement
                    // is detected below by the real desktop position.
                    q.wake |= pressed != 0 || scroll != 0.;
                });
            }
            // DefWindowProc must clean up foreground packets.
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_THEMECHANGED => QUEUE.with_borrow_mut(|q| {
            q.refresh = true;
            q.messages.push((h, msg, 0, 0));
        }),
        WM_DPICHANGED => {
            // Query geometry ourselves. Never dereference posted message data.
            QUEUE.with_borrow_mut(|q| {
                q.refresh = true;
                q.messages.push((h, msg, 0, 0));
            });
            return 0;
        }
        WM_ACTIVATE => {
            QUEUE.with_borrow_mut(|q| q.messages.push((h, msg, w, l)));
            // Keep the picker and About legible while the chicken follows
            // the pointer over them. Return to normal when focus leaves.
            if !unsafe { GetWindow(h, GW_OWNER) }.is_null() {
                let level = if w as u16 == WA_INACTIVE as u16 {
                    HWND_NOTOPMOST
                } else {
                    HWND_TOPMOST
                };
                unsafe {
                    SetWindowPos(
                        h,
                        level,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
                    );
                }
            }
        }
        WM_TIMER if w == RETRY_TRAY => {
            QUEUE.with_borrow_mut(|q| q.messages.push((h, msg, w, l)));
            return 0;
        }
        WM_TIMER => {
            unsafe {
                InvalidateRect(h, null(), 0);
            }
            return 0;
        }
        WM_HOTKEY | WM_HSCROLL | WM_COMMAND | WM_CLOSE | TRAY | HOLD_FRAME | REOPEN => {
            QUEUE.with_borrow_mut(|q| q.messages.push((h, msg, w, l)));
            return 0;
        }
        _ if msg != 0 && TASKBAR.with(|id| msg == *id) => {
            QUEUE.with_borrow_mut(|q| q.messages.push((h, msg, w, l)));
            return 0;
        }
        _ => {}
    }
    unsafe { DefWindowProcW(h, msg, w, l) }
}
unsafe extern "system" fn picture_proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_DPICHANGED {
        QUEUE.with_borrow_mut(|q| q.refresh = true);
        return 0;
    }
    unsafe { DefWindowProcW(h, msg, w, l) }
}
fn register() -> Result<()> {
    unsafe {
        let portrait = LoadIconW(instance(), 1 as PCWSTR);
        check((!portrait.is_null()) as i32, "Loading the Floxxy icon")?;
        for (name, proc) in [
            (w!("Floxxy.Host"), Some(procedure as _)),
            (w!("Floxxy.Panel"), Some(procedure as _)),
            (w!("Floxxy.Picture"), Some(picture_proc as _)),
        ] {
            let class = WNDCLASSW {
                hInstance: instance(),
                lpfnWndProc: proc,
                hIcon: portrait,
                lpszClassName: name,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                ..Default::default()
            };
            check(RegisterClassW(&class) as i32, "RegisterClassW")?;
        }
    }
    Ok(())
}

fn console() {
    unsafe {
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        if out.is_null() || out == INVALID_HANDLE_VALUE {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}
fn notify_error(message: &str) {
    // MessageBox has its own modal loop. Keep the simulation thread free.
    let message = message.to_owned();
    let _ = std::thread::Builder::new()
        .name("Floxxy notice".into())
        .spawn(move || report_error(&message));
}
pub fn report_error(message: &str) {
    if env::args_os().nth(1).is_some() {
        console();
        eprintln!("{message}");
        if let Some(dir) = test_output() {
            let _ = fs::write(dir.join("error.txt"), message);
        }
    } else {
        unsafe {
            MessageBoxW(
                null_mut(),
                wide(&format!(
                    "Floxxy couldn’t complete that action.\n\n{message}"
                ))
                .as_ptr(),
                w!("Floxxy"),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}
fn test_output() -> Option<PathBuf> {
    if !cfg!(feature = "desktop-tests") {
        return None;
    }
    (env::args_os().nth(1)?.to_str()? == "--test-output")
        .then(|| env::args_os().nth(2).map(PathBuf::from))
        .flatten()
}
fn settings_file() -> Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    let root = env::var_os("LOCALAPPDATA")
        .filter(|v| !v.is_empty())
        .or_else(|| {
            let mut buf = [0u16; 260];
            let hr = unsafe {
                SHGetFolderPathW(
                    null_mut(),
                    CSIDL_LOCAL_APPDATA as _,
                    null_mut(),
                    SHGFP_TYPE_CURRENT as _,
                    buf.as_mut_ptr(),
                )
            };
            let end = buf.iter().position(|&c| c == 0)?;
            (hr >= 0 && end > 0).then(|| std::ffi::OsString::from_wide(&buf[..end]))
        })
        .ok_or("Windows did not provide a local settings folder.")?;
    Ok(PathBuf::from(root).join("Floxxy/settings.txt"))
}

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
fn startup_command() -> Result<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;
    Ok(std::iter::once(34)
        .chain(env::current_exe()?.as_os_str().encode_wide())
        .chain([34, 0])
        .collect())
}
// Read-only hint. Explorer owns this value. Never write over a
// user decision in Task Manager. Unknown encodings stay untouched.
fn disabled_by_windows() -> bool {
    let mut data = [0u8; 64];
    let mut bytes = data.len() as u32;
    let key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            w!("Floxxy"),
            RRF_RT_REG_BINARY,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut bytes,
        ) == ERROR_SUCCESS
            && bytes >= 4
            && matches!(data[..4], [3 | 7, 0, 0, 0])
    }
}
fn startup_enabled() -> bool {
    if disabled_by_windows() {
        return false;
    }
    let Ok(command) = startup_command() else {
        return false;
    };
    let mut value = [0u16; 261];
    let mut bytes = size_of_val(&value) as u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            w!("Floxxy"),
            RRF_RT_REG_SZ,
            null_mut(),
            value.as_mut_ptr().cast(),
            &mut bytes,
        ) == ERROR_SUCCESS
            && value.get(..bytes as usize / 2) == Some(command.as_slice())
    }
}
fn startup(enable: bool) -> Result<()> {
    if enable && disabled_by_windows() {
        return Err("Turn Floxxy on in Settings under Apps, then Startup.".into());
    }
    let status = unsafe {
        if enable {
            let quoted = startup_command()?;
            if quoted.len() > 261 {
                return Err(
                    "The path to Floxxy is too long for Windows to start it at login.".into(),
                );
            }
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                w!("Floxxy"),
                REG_SZ,
                quoted.as_ptr().cast(),
                (quoted.len() * 2) as _,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Floxxy"))
        }
    };
    if status != ERROR_SUCCESS && (enable || status != ERROR_FILE_NOT_FOUND) {
        return Err(io::Error::from_raw_os_error(status as _).into());
    }
    Ok(())
}

pub fn run() -> Result<()> {
    let arg = env::args_os().nth(1);
    let mode = arg.as_deref().and_then(|a| a.to_str());
    if mode == Some("--version") {
        console();
        println!("Floxxy {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let test = mode == Some("--self-test");
    let output = test_output();
    if arg.is_some() && !test && output.is_none() {
        return Err("Use --version or --self-test.".into());
    }
    if test {
        console();
    }
    if let Some(dir) = &output {
        fs::create_dir_all(dir)?;
    }
    unsafe {
        let mutex = CreateMutexW(null(), 0, w!("Local\\Floxxy.Desktop"));
        let exists = GetLastError() == ERROR_ALREADY_EXISTS;
        check((!mutex.is_null()) as i32, "CreateMutexW")?;
        // Retain the handle for the process lifetime. Windows closes it even on a forced exit.
        if exists {
            if !test {
                let h = FindWindowW(w!("Floxxy.Host"), w!("Floxxy"));
                if !h.is_null() {
                    let mut pid = 0;
                    GetWindowThreadProcessId(h, &mut pid);
                    if pid != 0 {
                        AllowSetForegroundWindow(pid);
                    }
                    PostMessageW(h, REOPEN, 0, 0);
                }
            }
            return if test {
                Err("Floxxy is already running.".into())
            } else {
                Ok(())
            };
        }
    }
    unsafe {
        use windows::Win32::System::WinRT::*;
        use windows_sys::Win32::UI::Controls::{
            ICC_BAR_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx,
        };
        let _ = RoInitialize(RO_INIT_SINGLETHREADED);
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as _,
            dwICC: ICC_BAR_CLASSES,
        });
    }
    register()?;
    let host = Window::new(
        w!("Floxxy.Host"),
        "Floxxy",
        WS_POPUP,
        WS_EX_TOOLWINDOW,
        0,
        0,
    )?;

    let hotkey = unsafe {
        RegisterHotKey(
            host.0,
            1,
            MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
            b'F' as u32,
        )
    } != 0;
    let mut tray = Tray::new(host.0);
    let mut app = session::App::new(host.0, hotkey, output, test)?;
    if test {
        tray.check_icons()?;
        app.self_test()?;
    } else {
        tray.refresh();
        app.run(&mut tray)?;
        #[cfg(feature = "desktop-tests")]
        profile::save()?;
    }
    if hotkey {
        unsafe {
            UnregisterHotKey(host.0, 1);
        }
    }
    Ok(())
}
