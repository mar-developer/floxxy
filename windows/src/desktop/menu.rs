use super::*;

pub const TRAY: u32 = WM_APP + 1;
pub const SOUNDS: u16 = 10;
pub const PICK: u16 = 11;
pub const PAUSE: u16 = 12;
pub const STARTUP: u16 = 13;
pub const ABOUT: u16 = 14;
pub const QUIT: u16 = 15;
pub const SITE: u16 = 16;
pub const PRIVACY: u16 = 18;
#[cfg(not(feature = "store"))]
pub const RELEASES: u16 = 17;
pub const SCREENSHOTS: u16 = 19;
pub const SMALL: u16 = 20;
pub const MEDIUM: u16 = 21;
pub const LARGE: u16 = 22;
pub const VOLUME: u16 = 100;
pub const CHICKEN: u16 = 300;

// Use the same order and names for drawing, keyboard navigation and accessibility.
pub const LINKS: &[(u16, &str, PCWSTR)] = &[
    (SITE, "floxxy.reymar.app", w!("https://floxxy.reymar.app")),
    (PRIVACY, "Privacy", w!("https://floxxy.reymar.app/privacy")),
    #[cfg(not(feature = "store"))]
    (
        RELEASES,
        "Check for updates",
        w!("https://github.com/mar-developer/floxxy/releases"),
    ),
];

pub const RETRY_TRAY: usize = 42;
pub struct Tray(NOTIFYICONDATAW);
impl Tray {
    pub fn new(host: HWND) -> Self {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as _,
            hWnd: host,
            uID: 1,
            uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE | NIF_SHOWTIP,
            uCallbackMessage: TRAY,
            ..Default::default()
        };
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        let tip = wide("Floxxy");
        data.szTip[..tip.len()].copy_from_slice(&tip);
        Self(data)
    }
    fn light_taskbar() -> bool {
        // Explorer's system theme can differ from the app theme. If the
        // preference is absent, use a white mark for the default dark bar.
        let mut light = 0u32;
        let mut bytes = size_of_val(&light) as u32;
        unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
                w!("SystemUsesLightTheme"),
                RRF_RT_REG_DWORD,
                null_mut(),
                (&raw mut light).cast(),
                &mut bytes,
            ) == ERROR_SUCCESS
                && light != 0
        }
    }

    fn icon(host: HWND, light: bool) -> Result<HICON> {
        let side = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForWindow(host)) }.max(16);
        let id = if light { 2 } else { 3 };
        let icon = unsafe {
            LoadImageW(
                instance(),
                id as PCWSTR,
                IMAGE_ICON,
                side,
                side,
                LR_DEFAULTCOLOR,
            )
        };
        check((!icon.is_null()) as i32, "Loading the tray icon")?;
        Ok(icon)
    }

    pub fn check_icons(&self) -> Result<()> {
        for light in [true, false] {
            let icon = Self::icon(self.0.hWnd, light)?;
            unsafe {
                DestroyIcon(icon);
            }
        }
        println!("PASS. Portrait and both taskbar icons loaded.");
        Ok(())
    }

    pub fn refresh(&mut self) {
        // Explorer can send TaskbarCreated with the icon still present
        // (scale change), absent (restart), or before it is ready at login.
        unsafe {
            if let Ok(icon) = Self::icon(self.0.hWnd, Self::light_taskbar()) {
                let old = std::mem::replace(&mut self.0.hIcon, icon);
                if !old.is_null() {
                    DestroyIcon(old);
                }
                if (Shell_NotifyIconW(NIM_MODIFY, &self.0) != 0
                    || Shell_NotifyIconW(NIM_ADD, &self.0) != 0)
                    && Shell_NotifyIconW(NIM_SETVERSION, &self.0) != 0
                {
                    KillTimer(self.0.hWnd, RETRY_TRAY);
                    return;
                }
            }
            SetTimer(self.0.hWnd, RETRY_TRAY, 2000, None);
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            KillTimer(self.0.hWnd, RETRY_TRAY);
            Shell_NotifyIconW(NIM_DELETE, &self.0);
            DestroyIcon(self.0.hIcon);
        }
    }
}
