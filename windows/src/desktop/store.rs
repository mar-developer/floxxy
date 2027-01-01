//! Package identity is required here. Never fall back to the free app's Run key.
use super::*;
use windows::{
    ApplicationModel::{
        Activation::ActivationKind, AppInstance, StartupTask, StartupTaskState as State,
    },
    Storage::ApplicationData,
    core::h,
};

pub(super) fn store_settings() -> Result<PathBuf> {
    let folder = ApplicationData::Current()?.LocalFolder()?.Path()?;
    let file = PathBuf::from(folder.to_os_string()).join("settings.txt");
    if let Ok(previous) = settings_file() {
        Settings::import_once(&file, &previous);
    }
    Ok(file)
}

pub(super) fn manual_launch() -> bool {
    // Direct executable launches may have no activation information.
    let kind = AppInstance::GetActivatedEventArgs()
        .and_then(|args| args.Kind())
        .ok();
    is_manual(kind)
}

fn is_manual(kind: Option<ActivationKind>) -> bool {
    kind != Some(ActivationKind::StartupTask)
}

// Only an explicit "no package" from Windows identifies a free host.
// A packaged copy or any uncertainty takes the ordinary reopen path.
pub(super) fn take_over_free(mutex: HANDLE) -> bool {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::Storage::Packaging::Appx::GetPackageFullName;

    unsafe {
        let host = FindWindowW(w!("Floxxy.Host"), w!("Floxxy"));
        let mut pid = 0;
        if host.is_null() || GetWindowThreadProcessId(host, &mut pid) == 0 || pid == 0 {
            return false;
        }
        let handle = OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            0,
            pid,
        );
        if handle.is_null() {
            return false;
        }
        // Keep the process object alive while checking and waiting for this PID.
        let process = OwnedHandle::from_raw_handle(handle);
        let mut length = 0;
        if GetPackageFullName(handle, &mut length, null_mut()) != APPMODEL_ERROR_NO_PACKAGE {
            return false;
        }
        let mut path = vec![0u16; 32768];
        length = path.len() as u32;
        if QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut length) == 0 {
            return false;
        }
        let image = String::from_utf16_lossy(&path[..length as usize]);
        let file = image.rsplit('\\').next().unwrap_or_default();
        if !file.eq_ignore_ascii_case("Floxxy.exe")
            && !file.eq_ignore_ascii_case("floxxy-windows.exe")
        {
            return false;
        }

        // Free builds keep the mutex open but never own it. Take ownership
        // without waiting so two simultaneous Store launches can't both win.
        if !matches!(
            WaitForSingleObject(mutex, 0),
            WAIT_OBJECT_0 | WAIT_ABANDONED
        ) {
            return false;
        }
        let mut owner = 0;
        GetWindowThreadProcessId(host, &mut owner);
        let exited = owner == pid && request_quit(host, process.as_raw_handle());
        ReleaseMutex(mutex);
        exited
    }
}

fn request_quit(host: HWND, process: HANDLE) -> bool {
    // A posted close would still be waiting when a stalled app recovered,
    // ahead of the fallback picker request. Cancel an undelivered close.
    const TIMEOUT_MS: u32 = 2000;
    let start = Instant::now();
    unsafe {
        if SendMessageTimeoutW(host, WM_CLOSE, 0, 0, SMTO_BLOCK, TIMEOUT_MS, null_mut()) == 0 {
            return false;
        }
        // An acknowledgement alone doesn't mean the app has flushed its
        // settings and released the hotkey. Wait out the remaining budget.
        let remaining = TIMEOUT_MS.saturating_sub(start.elapsed().as_millis() as u32);
        WaitForSingleObject(process, remaining) == WAIT_OBJECT_0
    }
}

fn task() -> windows::core::Result<StartupTask> {
    StartupTask::GetAsync(h!("FloxxyStartup"))?.join()
}

pub(super) fn startup_enabled() -> bool {
    matches!(
        task().and_then(|t| t.State()),
        Ok(State::Enabled | State::EnabledByPolicy)
    )
}

fn check_state(state: State, enable: bool) -> Result<()> {
    match state {
        State::Enabled | State::EnabledByPolicy if enable => Ok(()),
        State::Disabled | State::DisabledByUser | State::DisabledByPolicy if !enable => Ok(()),
        State::DisabledByUser => Err("Turn Floxxy on in Settings under Apps, then Startup.".into()),
        State::DisabledByPolicy | State::EnabledByPolicy => {
            Err("Your organization manages this setting.".into())
        }
        _ => Err("Windows didn’t apply the change.".into()),
    }
}

pub(super) fn startup(enable: bool) -> Result<()> {
    let task = task()?;
    let state = match (task.State()?, enable) {
        (State::Disabled, true) => task.RequestEnableAsync()?.join()?,
        (State::Enabled, false) => {
            task.Disable()?;
            task.State()?
        }
        (state, _) => state,
    };
    check_state(state, enable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stalled_host_is_not_closed_after_fallback() {
        let host = Window::new(w!("STATIC"), "Test", WS_POPUP, 0, 0, 0).unwrap();
        let hwnd = host.0 as usize;
        // Deliberately stop pumping messages until the sender times out.
        let sender =
            std::thread::spawn(move || request_quit(hwnd as HWND, unsafe { GetCurrentProcess() }));
        assert!(!sender.join().unwrap());
        unsafe {
            let mut msg = MSG::default();
            assert_eq!(
                PeekMessageW(&mut msg, host.0, WM_CLOSE, WM_CLOSE, PM_REMOVE),
                0
            );
            assert_ne!(IsWindow(host.0), 0);
        }
    }

    #[test]
    fn only_sign_in_is_silent() {
        assert!(!is_manual(Some(ActivationKind::StartupTask)));
        assert!(is_manual(Some(ActivationKind::Launch)));
        assert!(is_manual(None));
    }

    #[test]
    fn respect_windows_and_policy() {
        assert!(check_state(State::Enabled, true).is_ok());
        assert!(check_state(State::Disabled, false).is_ok());
        assert!(check_state(State::EnabledByPolicy, false).is_err());
        assert!(check_state(State::DisabledByPolicy, true).is_err());
        let message = check_state(State::DisabledByUser, true)
            .unwrap_err()
            .to_string();
        assert!(message.contains("Settings under Apps, then Startup"));
    }
}
