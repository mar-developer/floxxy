//! Physical-pixel monitor geometry, raw mouse packets and layered windows.
use super::*;
use windows_sys::Win32::UI::Input::*;

pub fn monitors() -> Result<(Vec<Screen>, Rates)> {
    unsafe extern "system" fn visit(
        monitor: HMONITOR,
        _: HDC,
        rect: *mut RECT,
        data: LPARAM,
    ) -> i32 {
        // EnumDisplayMonitors calls synchronously, with one physical rect per monitor.
        unsafe {
            (*(data as *mut Vec<(HMONITOR, RECT)>)).push((monitor, *rect));
        }
        1
    }
    let mut frames: Vec<(HMONITOR, RECT)> = vec![];
    unsafe {
        check(
            EnumDisplayMonitors(null_mut(), null(), Some(visit), (&raw mut frames) as isize),
            "EnumDisplayMonitors",
        )?;
        let mut rates = Rates::default();
        let screens = frames
            .into_iter()
            .map(|(monitor, r)| {
                let mut info = MONITORINFOEXW::default();
                info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as _;
                if GetMonitorInfoW(monitor, &mut info.monitorInfo) != 0 {
                    let period = refresh_period(info.szDevice.as_ptr());
                    if info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0 {
                        rates.primary = period;
                    }
                    rates.outputs.push((r, period));
                }
                // GetDpiForWindow is aware of our v2 context. A hidden 1px window
                // also works on monitors the chicken hasn't yet visited.
                let probe =
                    Window::new(w!("STATIC"), "", WS_POPUP, WS_EX_TOOLWINDOW, r.left, r.top)?;
                let dpi = GetDpiForWindow(probe.0);
                check((dpi != 0) as i32, "GetDpiForWindow")?;
                Ok(screen(r.left, r.top, r.right, r.bottom, dpi))
            })
            .collect::<Result<_>>()?;
        Ok((screens, rates))
    }
}

pub fn register_mouse(host: HWND, paused: bool) -> Result<()> {
    let device = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 2,
        dwFlags: if paused {
            RIDEV_REMOVE
        } else {
            RIDEV_INPUTSINK
        },
        hwndTarget: if paused { null_mut() } else { host },
    };
    unsafe {
        check(
            RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32),
            "RegisterRawInputDevices",
        )
    }
}
pub fn packet(handle: LPARAM) -> Option<(u8, f32)> {
    let mut raw = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    unsafe {
        if GetRawInputData(
            handle as _,
            RID_INPUT,
            (&raw mut raw).cast(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        ) == u32::MAX
            || raw.header.dwType != RIM_TYPEMOUSE
        {
            return None;
        }
        let buttons = raw.data.mouse.Anonymous.Anonymous;
        let flags = buttons.usButtonFlags as u32;
        let pressed = u8::from(flags & RI_MOUSE_LEFT_BUTTON_DOWN != 0)
            | (u8::from(flags & RI_MOUSE_RIGHT_BUTTON_DOWN != 0) << 1)
            | (u8::from(flags & RI_MOUSE_MIDDLE_BUTTON_DOWN != 0) << 2);
        let scroll = if flags & RI_MOUSE_WHEEL != 0 {
            buttons.usButtonData as i16 as f32 / WHEEL_DELTA as f32
        } else {
            0.
        };
        Some((pressed, scroll))
    }
}
pub fn held() -> Buttons {
    let down = |key: u16| u8::from(unsafe { GetAsyncKeyState(key as i32) } < 0);
    Buttons(down(VK_LBUTTON) | (down(VK_RBUTTON) << 1) | (down(VK_MBUTTON) << 2))
}
pub fn pointer() -> Option<Point> {
    let mut p = POINT::default();
    (unsafe { GetCursorPos(&mut p) } != 0).then_some(Point {
        x: p.x as f32,
        y: p.y as f32,
    })
}

pub const ALPHA: BLENDFUNCTION = BLENDFUNCTION {
    BlendOp: AC_SRC_OVER as _,
    BlendFlags: 0,
    SourceConstantAlpha: 255,
    AlphaFormat: AC_SRC_ALPHA as _,
};

/// One selected top-down BGRA bitmap. Never let the pixel pointer escape its owner.
pub struct Bitmap {
    pub dc: HDC,
    pub image: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    pub w: i32,
    pub h: i32,
}
impl Bitmap {
    pub fn new(w: i32, h: i32) -> Result<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as _,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = null_mut();
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            check((!dc.is_null()) as i32, "CreateCompatibleDC")?;
            let image = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if image.is_null() {
                let error = last("CreateDIBSection");
                DeleteDC(dc);
                return Err(error);
            }
            let old = SelectObject(dc, image);
            if old.is_null() {
                let error = last("SelectObject");
                DeleteDC(dc);
                DeleteObject(image);
                return Err(error);
            }
            Ok(Self {
                dc,
                image,
                old,
                bits: bits.cast(),
                w,
                h,
            })
        }
    }
}
impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.image);
            DeleteDC(self.dc);
        }
    }
}

// Before Windows 10 version 2004, exclusion would leave a blank box.
// RtlGetVersion reads the build without a compatibility manifest.
pub fn can_exclude_from_capture() -> bool {
    use windows_sys::{
        Wdk::System::SystemServices::RtlGetVersion,
        Win32::System::SystemInformation::OSVERSIONINFOW,
    };
    static SUPPORTED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        let mut version = OSVERSIONINFOW {
            dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
            ..Default::default()
        };
        unsafe { RtlGetVersion(&mut version) == 0 && version.dwBuildNumber >= 19041 }
    });
    *SUPPORTED
}

fn set_capture(window: HWND, screenshots: bool) {
    if can_exclude_from_capture() {
        let affinity = if screenshots {
            WDA_NONE
        } else {
            WDA_EXCLUDEFROMCAPTURE
        };
        // Capture is best effort. Keep displaying the chicken if Windows refuses.
        unsafe {
            SetWindowDisplayAffinity(window, affinity);
        }
    }
}

struct Overlay {
    window: Window,
    surface: Bitmap,
    bounds: Bounds,
}
fn present(old: Option<Overlay>, p: Picture) -> Result<Overlay> {
    let b = Bounds::from(&p);
    if b.w <= 0 || b.h <= 0 {
        return Err("The chicken picture has no desktop area.".into());
    }
    let mut upload = p.changed;
    let mut view = match old {
        Some(mut view) => {
            if (view.bounds.w, view.bounds.h) != (b.w, b.h) {
                view.surface = Bitmap::new(b.w, b.h)?;
                upload = true;
            }
            view
        }
        None => {
            upload = true;
            let style = WS_EX_LAYERED
                | WS_EX_TRANSPARENT
                | WS_EX_NOACTIVATE
                | WS_EX_TOOLWINDOW
                | WS_EX_TOPMOST;
            Overlay {
                window: Window::new(w!("Floxxy.Picture"), "", WS_POPUP, style, b.x, b.y)?,
                surface: Bitmap::new(b.w, b.h)?,
                bounds: b,
            }
        }
    };
    unsafe {
        if upload {
            let surface = &mut view.surface;
            GdiFlush();
            // The selected DIB is top-down and has no scanline padding at 32 bpp.
            let dest = std::slice::from_raw_parts_mut(
                surface.bits,
                surface.w as usize * surface.h as usize * 4,
            );
            crate::raster::copy_picture(&p, b.w as _, b.h as _, dest)?;
            check(
                UpdateLayeredWindow(
                    view.window.0,
                    null_mut(),
                    &POINT { x: b.x, y: b.y },
                    &SIZE { cx: b.w, cy: b.h },
                    view.surface.dc,
                    &POINT::default(),
                    0,
                    &ALPHA,
                    ULW_ALPHA,
                ),
                "UpdateLayeredWindow",
            )?;
            // Keep the test counter in memory. No per-frame file I/O while profiling.
            #[cfg(feature = "desktop-tests")]
            SetWindowLongPtrW(
                view.window.0,
                GWLP_USERDATA,
                GetWindowLongPtrW(view.window.0, GWLP_USERDATA) + 1,
            );
        }
        // An upload already committed the pixels, size and position in
        // one call. A position-only change needs no second pixel copy.
        if !upload && b != view.bounds {
            check(
                SetWindowPos(
                    view.window.0,
                    null_mut(),
                    b.x,
                    b.y,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
                ),
                "Moving the chicken",
            )?;
        }
        #[cfg(feature = "desktop-tests")]
        if upload || b != view.bounds {
            profile::moved(upload);
        }
    }
    view.bounds = b;
    Ok(view)
}

#[derive(Default)]
pub struct Stack {
    windows: BTreeMap<u32, Overlay>,
    screenshots: bool,
    order: Vec<HWND>,
    next_order: Vec<HWND>,
    visible: bool,
    above: HWND,
    last_raise: Option<Instant>,
}

impl Stack {
    pub fn new(screenshots: bool) -> Self {
        Self {
            screenshots,
            ..Self::default()
        }
    }

    pub fn set_screenshots(&mut self, screenshots: bool) {
        self.screenshots = screenshots;
        for view in self.windows.values() {
            set_capture(view.window.0, screenshots);
        }
    }

    pub fn clear(&mut self) {
        self.windows.clear();
        self.order.clear();
        self.last_raise = None;
    }
    pub fn is_empty(&self) -> bool {
        self.windows.is_empty()
    }

    /// Returns whether this frame repositioned the stack in Z order.
    pub fn show<'a>(
        &mut self,
        pictures: impl Iterator<Item = Picture<'a>>,
        visible: bool,
        above: HWND,
        now: Instant,
    ) -> Result<bool> {
        self.next_order.clear();
        reconcile(&mut self.windows, pictures, |old, p| -> Result<_> {
            let new = old.is_none();
            let view = present(old, p)?;
            // The layered surface exists now, but the window is still hidden.
            if new {
                set_capture(view.window.0, self.screenshots);
            }
            self.next_order.push(view.window.0);
            Ok(view)
        })?;
        // Another topmost window (e.g. the taskbar) can overtake us even
        // when a lone bird has no reason to change its drawing order.
        let due = self
            .last_raise
            .is_some_and(|last| now.saturating_duration_since(last) >= Duration::from_secs(1));
        if !due && self.order == self.next_order && self.above == above && self.visible == visible {
            return Ok(false);
        }
        let flags = SWP_NOACTIVATE
            | SWP_NOMOVE
            | SWP_NOSIZE
            | if visible {
                SWP_SHOWWINDOW
            } else {
                SWP_HIDEWINDOW
            };
        // The core lists back to front. Place the front bird first, then
        // insert each remaining picture directly behind its predecessor.
        let mut predecessor = above;
        for &h in self.next_order.iter().rev() {
            check(
                unsafe { SetWindowPos(h, predecessor, 0, 0, 0, 0, flags) },
                "Stacking the chicken pictures",
            )?;
            predecessor = h;
        }
        std::mem::swap(&mut self.order, &mut self.next_order);
        self.last_raise = (!self.order.is_empty()).then_some(now);
        self.above = above;
        self.visible = visible;
        Ok(true)
    }
}

#[test]
fn screenshot_switch_covers_existing_and_new_pictures() {
    if !can_exclude_from_capture() {
        return;
    }
    register().unwrap();
    let mut stack = Stack::new(false);
    for (count, screenshots) in [(2, false), (3, true), (4, false)] {
        stack.set_screenshots(screenshots);
        let pictures = (0..count).map(|id| Picture {
            id,
            x: 0.,
            y: 0.,
            w: 2.,
            h: 2.,
            width_px: 1,
            height_px: 1,
            pixels: &[255, 0, 0, 255],
            changed: true,
        });
        stack
            .show(pictures, false, HWND_TOPMOST, Instant::now())
            .unwrap();
        for view in stack.windows.values() {
            let mut affinity = 0;
            assert_ne!(
                unsafe { GetWindowDisplayAffinity(view.window.0, &mut affinity) },
                0
            );
            assert_eq!(
                affinity,
                if screenshots {
                    WDA_NONE
                } else {
                    WDA_EXCLUDEFROMCAPTURE
                }
            );
        }
    }
}

// Exercise actual layered HWNDs without ever making them visible.
pub fn check_stack() -> Result<()> {
    let mut stack = Stack::default();
    let mut ids = [9, 3, 7, 4, 2, 13, 11, 16, 5, 8, 1];
    let now = Instant::now();
    for frame in 0..4 {
        if frame == 2 {
            ids.reverse();
        }
        let active = if frame == 3 { &ids[..2] } else { &ids[..] };
        let pictures = active.iter().map(|&id| {
            let moved = frame > 0 && id == 9;
            Picture {
                id,
                x: 10.,
                y: if moved { 12. } else { 10. },
                w: if moved { 4. } else { 2. },
                h: 2.,
                width_px: 1,
                height_px: 1,
                pixels: if moved {
                    &[0, 0, 255, 255]
                } else {
                    &[255, 0, 0, 255]
                },
                changed: frame == 0 || (frame == 1 && moved),
            }
        });
        if stack.show(pictures, false, HWND_TOPMOST, now)? != (frame != 1) {
            return Err(format!("Incorrect restack decision at frame {frame}").into());
        }
        let expected: Vec<_> = active.iter().map(|id| stack.windows[id].window.0).collect();
        check_hidden_order(&expected, &format!("frame {frame}"))?;
        if stack.windows.len() != active.len() {
            return Err("Obsolete picture remained".into());
        }
        if frame == 1 {
            let mut rect = RECT::default();
            check(
                unsafe { GetWindowRect(stack.windows[&9].window.0, &mut rect) },
                "Reading the moved picture",
            )?;
            if (rect.left, rect.top, rect.right, rect.bottom) != (10, 12, 14, 14) {
                return Err("The resized picture moved to the wrong box".into());
            }
        }
    }
    println!(
        "PASS. Eleven hidden layered pictures, back picture moved and resized, order reversed, nine removed."
    );
    check_topmost_recovery()?;
    measure_stack()
}

fn check_hidden_order(expected: &[HWND], stage: &str) -> Result<()> {
    unsafe extern "system" fn collect(h: HWND, data: LPARAM) -> i32 {
        unsafe {
            (*(data as *mut Vec<HWND>)).push(h);
        }
        1
    }
    let mut observed: Vec<HWND> = Vec::new();
    check(
        unsafe { EnumWindows(Some(collect), (&raw mut observed) as LPARAM) },
        "Reading hidden window order",
    )?;
    observed.retain(|h| expected.contains(h));
    if observed.iter().rev().ne(expected)
        || expected.iter().any(|&h| unsafe { IsWindowVisible(h) } != 0)
    {
        return Err(format!("Hidden picture order failed at {stage}. Expected back to front {expected:?}, observed front to back {observed:?}").into());
    }
    Ok(())
}

fn check_topmost_recovery() -> Result<()> {
    let mut stack = Stack::default();
    let now = Instant::now();
    let pictures = || {
        [9, 2, 4]
            .map(|id| Picture {
                id,
                x: 10.,
                y: 10.,
                w: 1.,
                h: 1.,
                width_px: 1,
                height_px: 1,
                pixels: &[0, 0, 255, 255],
                changed: false,
            })
            .into_iter()
    };
    stack.show(pictures(), false, HWND_TOPMOST, now)?;
    let [back, middle, front] = [9, 2, 4].map(|id| stack.windows[&id].window.0);
    let other = Window::new(
        w!("Floxxy.Picture"),
        "",
        WS_POPUP,
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
        10,
        10,
    )?;
    check(
        unsafe {
            SetWindowPos(
                other.0,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_HIDEWINDOW,
            )
        },
        "Raising the hidden test window",
    )?;
    let covered = [back, middle, front, other.0];
    check_hidden_order(&covered, "overtaken")?;
    // Use the same frame clock as the live loop, advancing it explicitly
    // here so the deadline test is independent of VM scheduling delays.
    for (ms, should_raise) in [(999, false), (1000, true), (1001, false)] {
        if stack.show(
            pictures(),
            false,
            HWND_TOPMOST,
            now + Duration::from_millis(ms),
        )? != should_raise
        {
            return Err(format!("Unexpected topmost refresh at {ms} ms").into());
        }
        let recovered = [other.0, back, middle, front];
        check_hidden_order(
            if ms < 1000 { &covered } else { &recovered },
            &format!("{ms} ms"),
        )?;
    }
    println!(
        "PASS. Three hidden pictures overtaken by another topmost window, recovered at 1000 ms in the same order."
    );
    Ok(())
}

// Time the window calls, without the cost of drawing poses or waiting for
// a screen refresh. Run only on the hidden self-test path.
fn measure_stack() -> Result<()> {
    let mut stack = Stack::default();
    let pixels = vec![255; 180 * 180 * 4];
    let mut ids = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    // Isolate the cost of order changes from periodic raises. Instant::now
    // still measures the real duration of each set of window calls.
    let now = Instant::now();
    for mode in ["warmup", "move", "upload", "upload and reverse"] {
        let mut samples = Vec::new();
        let mut restacks = 0;
        for i in 0..60 {
            if mode == "upload and reverse" {
                ids.reverse();
            }
            let pictures = ids.iter().map(|&id| Picture {
                id,
                x: 10. + (i % 2) as f32,
                y: 10.,
                w: 180.,
                h: 180.,
                width_px: 180,
                height_px: 180,
                pixels: &pixels,
                changed: mode != "move",
            });
            let start = Instant::now();
            restacks += usize::from(stack.show(pictures, false, HWND_TOPMOST, now)?);
            samples.push(start.elapsed().as_micros());
        }
        if mode == "warmup" {
            continue;
        }
        if restacks != if mode == "upload and reverse" { 60 } else { 0 } {
            return Err(format!("Unexpected restacks for {mode}: {restacks}").into());
        }
        samples.sort_unstable();
        println!(
            "11 hidden pictures 180x180, {mode}, 60 frames: {restacks} restacks, median {} us, p95 {} us",
            (samples[29] + samples[30]) / 2,
            samples[56]
        );
    }
    Ok(())
}

pub fn refresh_number() -> Option<u64> {
    use windows_sys::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmGetCompositionTimingInfo};
    let mut timing = DWM_TIMING_INFO {
        cbSize: size_of::<DWM_TIMING_INFO>() as _,
        ..Default::default()
    };
    let ok = unsafe { DwmGetCompositionTimingInfo(null_mut(), &mut timing) } >= 0;
    (ok && timing.cRefresh != 0).then_some(timing.cRefresh)
}

// DWM's counter is desktop-wide. On a slower secondary display also
// limit steps by that output's own mode. Query modes only on layout changes.
pub struct Rates {
    pub primary: Duration,
    outputs: Vec<(RECT, Duration)>,
}
impl Default for Rates {
    fn default() -> Self {
        Self {
            primary: refresh_period(null()),
            outputs: vec![],
        }
    }
}
impl Rates {
    pub fn for_stack(&self, stack: &Stack) -> Duration {
        self.outputs
            .iter()
            .filter(|(r, _)| {
                stack.windows.values().any(|v| {
                    let b = v.bounds;
                    b.x < r.right && b.x + b.w > r.left && b.y < r.bottom && b.y + b.h > r.top
                })
            })
            .map(|(_, period)| *period)
            .max()
            .unwrap_or(self.primary)
    }
}
fn refresh_period(device: PCWSTR) -> Duration {
    let mut mode = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as _,
        ..Default::default()
    };
    let ok = unsafe { EnumDisplaySettingsW(device, ENUM_CURRENT_SETTINGS, &mut mode) } != 0;
    let hz = if ok && mode.dmDisplayFrequency > 1 {
        mode.dmDisplayFrequency
    } else {
        60
    };
    Duration::from_secs_f64(1. / f64::from(hz))
}
