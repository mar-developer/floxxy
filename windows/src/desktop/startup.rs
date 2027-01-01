use super::*;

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
pub(super) fn startup_enabled() -> bool {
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
pub(super) fn startup(enable: bool) -> Result<()> {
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
