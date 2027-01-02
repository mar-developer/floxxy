//! The parent paints one sheet. Native child controls provide focus, checked
//! states, accessible names and standard actions to assistive technology.
mod canvas;
mod paint;
mod previews;
use super::*;
use crate::grid::Grid;
use canvas::*;
use previews::Previews;
use windows::Win32::{
    Foundation::HWND as AccessibleWindow,
    System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
    UI::Accessibility::{CLSID_AccPropServices, IAccPropServices, PROPID_ACC_NAME},
};
use windows_sys::Win32::UI::Controls::{TBM_SETPOS, TBM_SETRANGE, TRACKBAR_CLASSW};

pub const PANEL: u16 = 30;
pub const SAMPLE: u16 = 31;
pub const SLIDER: u16 = 32;
pub const CLOSE: u16 = 33;
const TITLE: f32 = 32.;
const ROW: f32 = 124.;
const COL: f32 = 108.;

fn startup_y() -> f32 {
    if display::can_exclude_from_capture() {
        213.
    } else {
        179.
    }
}

struct Control {
    id: u16,
    window: HWND,
    r: BoxF,
}
fn tile(index: usize) -> BoxF {
    rect(
        136. + (index % 3) as f32 * COL,
        TITLE + 24. + (index / 3) as f32 * ROW,
        104.,
        120.,
    )
}

unsafe extern "system" fn control_proc(
    h: HWND,
    m: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    unsafe {
        match m {
            WM_ERASEBKGND | WM_PRINTCLIENT => 1,
            WM_PAINT => {
                ValidateRect(h, null());
                0
            }
            _ => DefSubclassProc(h, m, w, l),
        }
    }
}

pub struct Panel {
    pub window: Window,
    pub kind: u16,
    canvas: Canvas,
    controls: Vec<Control>,
    scale: f32,
    previews: Option<Previews>,
    pub closing: bool,
    pressed: Option<u16>,
    hover: Option<u16>,
    keyboard: bool,
    selected: usize,
    grid: Grid,
    slider_label: Option<IAccPropServices>,
    from: BoxF,
    changed: Instant,
    opened: Instant,
    transition: Instant,
    progress: f32,
    origin: POINT,
    position: RECT,
    drag: Option<(f32, f32)>,
    last_preview: Instant,
    #[cfg(feature = "desktop-tests")]
    new_preview: bool,
    hotkey: bool,
}

impl Drop for Panel {
    fn drop(&mut self) {
        if let Some(service) = self.slider_label.take() {
            unsafe {
                let child = GetDlgItem(self.window.0, SLIDER as _);
                let _ = service.ClearHwndProps(
                    AccessibleWindow(child),
                    OBJID_CLIENT as _,
                    CHILDID_SELF,
                    &[PROPID_ACC_NAME],
                );
            }
        }
    }
}

impl Panel {
    pub fn new(
        kind: u16,
        owner: HWND,
        origin: POINT,
        s: &Settings,
        hotkey: bool,
        visible: bool,
    ) -> Result<Self> {
        // One client surface including the draggable caption. The close
        // button is a standard named button, with no modal caption loop.
        let title = match kind {
            PICK => "Pick a chicken",
            ABOUT => "About Floxxy",
            _ => "Floxxy",
        };
        let h = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST,
                w!("Floxxy.Panel"),
                wide(title).as_ptr(),
                WS_POPUP,
                origin.x,
                origin.y,
                1,
                1,
                owner,
                null_mut(),
                instance(),
                null(),
            )
        };
        check((!h.is_null()) as _, "Opening Floxxy")?;
        let window = Window(h);
        let mut theme = Theme::read();
        theme.apply(h);
        let selected = Engine::catalog()
            .iter()
            .position(|c| c.id == s.chicken)
            .unwrap_or(0);
        let now = Instant::now();
        #[cfg(feature = "desktop-tests")]
        if kind == PICK {
            profile::begin();
        }
        let grid = Grid::new(Engine::catalog());
        let mut p = Self {
            window,
            kind,
            canvas: Canvas::new(theme)?,
            controls: vec![],
            scale: 1.,
            previews: None,
            closing: false,
            pressed: None,
            hover: None,
            keyboard: false,
            selected,
            from: tile(grid.cells.get(selected).copied().unwrap_or(0)),
            grid,
            slider_label: None,
            changed: now,
            opened: now,
            transition: now,
            progress: if visible { 0. } else { 1. },
            origin,
            position: RECT::default(),
            drag: None,
            last_preview: now,
            #[cfg(feature = "desktop-tests")]
            new_preview: false,
            hotkey,
        };
        p.controls()?;
        p.layout(true, s)?;
        p.sync(s);
        if visible {
            p.transition = Instant::now();
            p.animate(0.02)?;
            unsafe {
                ShowWindow(h, SW_SHOWNORMAL);
                SetForegroundWindow(h);
                SetFocus(if kind == PICK {
                    p.controls.get(selected).map_or(h, |c| c.window)
                } else {
                    p.controls[0].window
                });
            }
        } else if let Some(worker) = &mut p.previews {
            worker.wait_for_first()?;
        }
        Ok(p)
    }
    fn add(&mut self, id: u16, label: &str, r: BoxF) -> Result<()> {
        let (class, style) = match id {
            SLIDER => (TRACKBAR_CLASSW, 0),
            SOUNDS | PAUSE | SCREENSHOTS | STARTUP => (w!("BUTTON"), BS_CHECKBOX),
            SMALL | MEDIUM | LARGE | CHICKEN.. => (w!("BUTTON"), BS_RADIOBUTTON),
            _ => (w!("BUTTON"), BS_PUSHBUTTON),
        };
        unsafe {
            let child = CreateWindowExW(
                WS_EX_TRANSPARENT,
                class,
                wide(label).as_ptr(),
                WS_VISIBLE | WS_TABSTOP | WS_CHILD | style as u32,
                0,
                0,
                1,
                1,
                self.window.0,
                id as usize as _,
                instance(),
                null(),
            );
            check((!child.is_null()) as _, "Creating a control")?;
            check(
                SetWindowSubclass(child, Some(control_proc), 1, 0),
                "Preparing a control",
            )?;
            if id == SLIDER {
                SendMessageW(child, TBM_SETRANGE, 0, 100 << 16);
                // Trackbars normally infer a name from a preceding static
                // label. The Sounds switch is a separate, named control.
                if let Ok(service) = CoCreateInstance::<_, IAccPropServices>(
                    &CLSID_AccPropServices,
                    None,
                    CLSCTX_INPROC_SERVER,
                ) && service
                    .SetHwndPropStr(
                        AccessibleWindow(child),
                        OBJID_CLIENT as _,
                        CHILDID_SELF,
                        PROPID_ACC_NAME,
                        windows::core::w!("Volume"),
                    )
                    .is_ok()
                {
                    self.slider_label = Some(service);
                }
            }
            self.controls.push(Control {
                id,
                r,
                window: child,
            });
        }
        Ok(())
    }
    fn controls(&mut self) -> Result<()> {
        match self.kind {
            PICK => {
                for (i, item) in Engine::catalog().iter().enumerate() {
                    self.add(
                        CHICKEN
                            .checked_add(u16::try_from(i)?)
                            .ok_or("Too many picker controls.")?,
                        &format!("{}, {}, {:?}", item.name, item.breed, item.body),
                        tile(self.grid.cells[i]),
                    )?;
                }
            }
            ABOUT => {
                for (row, &(id, name, _)) in LINKS.iter().enumerate() {
                    self.add(
                        id,
                        name,
                        rect(22., TITLE + 196. + 40. * row as f32, 242., 32.),
                    )?;
                }
            }
            _ => {
                self.add(SOUNDS, "Sounds", rect(6., 6., 250., 34.))?;
                self.add(SLIDER, "Volume", rect(8., 40., 246., 26.))?;
                self.add(PICK, "Pick a chicken…", rect(6., 77., 250., 34.))?;
                for (i, label) in ["Small", "Medium", "Large"].iter().enumerate() {
                    self.add(
                        SMALL + i as u16,
                        &format!("Size, {label}"),
                        rect(152. + i as f32 * 31., 115., 31., 26.),
                    )?;
                }
                self.add(PAUSE, "Pause", rect(6., 145., 250., 34.))?;
                if display::can_exclude_from_capture() {
                    self.add(
                        SCREENSHOTS,
                        "Show in screenshots",
                        rect(6., 179., 250., 34.),
                    )?;
                }
                let y = startup_y();
                self.add(STARTUP, "Start with Windows", rect(6., y, 250., 34.))?;
                self.add(ABOUT, "About Floxxy", rect(6., y + 45., 250., 34.))?;
                self.add(QUIT, "Quit", rect(6., y + 79., 250., 34.))?;
            }
        }
        if self.kind != PANEL {
            self.add(
                CLOSE,
                "Close",
                rect(self.dimensions().0 - 43., 2., 40., TITLE - 4.),
            )?;
        }
        Ok(())
    }
    pub fn sync(&mut self, s: &Settings) {
        for c in &self.controls {
            let checked = match c.id {
                SOUNDS => s.sounds,
                PAUSE => s.paused,
                SCREENSHOTS => s.screenshots,
                STARTUP => s.startup,
                SMALL => s.size == Size::Small,
                MEDIUM => s.size == Size::Medium,
                LARGE => s.size == Size::Large,
                SLIDER => {
                    unsafe {
                        SendMessageW(c.window, TBM_SETPOS, 0, s.volume as _);
                    }
                    continue;
                }
                CHICKEN.. => Engine::catalog()
                    .get((c.id - CHICKEN) as usize)
                    .is_some_and(|item| item.id == s.chicken),
                _ => continue,
            };
            unsafe {
                SendMessageW(c.window, BM_SETCHECK, checked as _, 0);
            }
        }
        let new = Engine::catalog()
            .iter()
            .position(|c| c.id == s.chicken)
            .unwrap_or(0);
        if new != self.selected {
            self.from = self.plate();
            self.selected = new;
            self.changed = Instant::now();
        }
        self.invalidate();
    }
    fn plate(&self) -> BoxF {
        let r = tile(self.grid.cells.get(self.selected).copied().unwrap_or(0));
        let t = self.changed.elapsed().as_secs_f32() * 23.;
        if self.canvas.t.reduced || t > 8. {
            return r;
        }
        let a = (1. + t) * libm::expf(-t);
        rect(
            r.left + (self.from.left - r.left) * a,
            r.top + (self.from.top - r.top) * a,
            104.,
            120.,
        )
    }
    fn invalidate(&self) {
        unsafe {
            InvalidateRect(self.window.0, null(), 0);
        }
    }
    fn dimensions(&self) -> (f32, f32) {
        match self.kind {
            PICK => (478., TITLE + 38. + ROW * self.grid.breeds.len() as f32),
            ABOUT => (286., TITLE + 208. + 40. * LINKS.len() as f32),
            _ => (262., startup_y() + 119.),
        }
    }
    pub fn layout(&mut self, center: bool, s: &Settings) -> Result<()> {
        let h = self.window.0;
        unsafe {
            if !center {
                let mut t = Theme::read();
                t.apply(h);
                self.canvas = Canvas::new(t)?;
            }
            let mut work = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as _,
                ..Default::default()
            };
            check(
                GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut work),
                "Reading the desktop",
            )?;
            let a = work.rcWork;
            let (width, height) = self.dimensions();
            let dpi = GetDpiForWindow(h);
            let k = dpi as f32 / 96.;
            let fit = libm::fminf(
                (a.right - a.left - 12) as f32 / width,
                (a.bottom - a.top - 12) as f32 / height,
            );
            self.scale = libm::fmaxf(0.5, libm::fminf(k * self.canvas.t.text_scale, fit));
            #[cfg(feature = "desktop-tests")]
            if self.kind == PICK
                && let Some(scale) = profile::scale()
            {
                self.scale = scale;
            }
            let px = |x: f32| (x * self.scale).round() as i32;
            let (w, height) = (px(width), px(height));
            let (x, y) = if !center {
                let mut current = RECT::default();
                GetWindowRect(h, &mut current);
                (current.left, current.top)
            } else if self.kind == PANEL {
                (self.origin.x - w / 2, self.origin.y - height - 8)
            } else {
                ((a.left + a.right - w) / 2, (a.top + a.bottom - height) / 2)
            };
            // Anchor the drag in logical units. Clamping to a work area mid-
            // drag would push the window back across the monitor boundary.
            let mut pointer = POINT::default();
            let (x, y) = if let Some((dx, dy)) = self.drag
                && GetCursorPos(&mut pointer) != 0
            {
                (pointer.x - px(dx), pointer.y - px(dy))
            } else {
                (
                    x.clamp(a.left + 4, (a.right - w - 4).max(a.left + 4)),
                    y.clamp(a.top + 4, (a.bottom - height - 4).max(a.top + 4)),
                )
            };
            self.position = RECT {
                left: x,
                top: y,
                right: x + w,
                bottom: y + height,
            };
            check(
                SetWindowPos(
                    h,
                    null_mut(),
                    x,
                    y,
                    w,
                    height,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                ),
                "Placing Floxxy",
            )?;
            for c in &self.controls {
                let r = c.r;
                MoveWindow(
                    c.window,
                    px(r.left),
                    px(r.top),
                    px(r.right) - px(r.left),
                    px(r.bottom) - px(r.top),
                    0,
                );
            }
            if self.kind != PANEL {
                Previews::resize(
                    &mut self.previews,
                    px(if self.kind == ABOUT { 92. } else { 78. }) as u32,
                    (self.kind == ABOUT).then_some(s.chicken),
                )?;
            }
            self.invalidate();
        }
        Ok(())
    }
    pub fn close(&mut self) {
        if !self.closing {
            self.closing = true;
            self.transition = Instant::now();
        }
    }
    fn animate(&mut self, p: f32) -> Result<()> {
        let h = self.window.0;
        let r = self.position;
        let amount = if self.canvas.t.reduced {
            0.
        } else {
            (1. - p) * 0.055
        };
        let left = (r.left as f32 + (self.origin.x - r.left) as f32 * amount).round() as i32;
        let top = (r.top as f32 + (self.origin.y - r.top) as f32 * amount).round() as i32;
        unsafe {
            let flags = GetWindowLongW(h, GWL_EXSTYLE) as u32;
            if p < 1. {
                if flags & WS_EX_LAYERED == 0 {
                    SetWindowLongW(h, GWL_EXSTYLE, (flags | WS_EX_LAYERED) as _);
                }
                SetLayeredWindowAttributes(h, 0, (p * 255.) as _, LWA_ALPHA);
            } else if flags & WS_EX_LAYERED != 0 {
                SetWindowLongW(h, GWL_EXSTYLE, (flags & !WS_EX_LAYERED) as _);
                self.canvas.t.apply(h);
            }
            check(
                SetWindowPos(
                    h,
                    null_mut(),
                    left,
                    top,
                    ((r.right - r.left) as f32 * (1. - amount)).round() as _,
                    ((r.bottom - r.top) as f32 * (1. - amount)).round() as _,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                ),
                "Animating Floxxy",
            )?;
        }
        self.progress = p;
        self.invalidate();
        Ok(())
    }
    pub fn update(&mut self) -> Result<bool> {
        let h = self.window.0;
        if self.closing || self.progress < 1. {
            let dt = self.transition.elapsed().as_secs_f32();
            self.transition = Instant::now();
            let p = if self.closing {
                self.progress - dt / 0.11
            } else {
                self.progress + dt / 0.15
            };
            if p <= 0. {
                return Ok(false);
            }
            self.animate(p.clamp(0., 1.))?;
        }
        if self.drag.is_some() || (self.pressed.is_some() && !self.keyboard) {
            unsafe {
                if GetCapture() != h || GetKeyState(VK_LBUTTON as _) >= 0 {
                    self.cancel_capture();
                }
            }
        }
        let mut point = POINT::default();
        let mut changed = false;
        unsafe {
            if GetCursorPos(&mut point) != 0 {
                let over = WindowFromPoint(point);
                let hover = self
                    .controls
                    .iter()
                    .find(|c| c.window == over)
                    .map(|c| c.id);
                changed = self.hover != hover;
                self.hover = hover;
            }
        }
        if self.kind == PICK && !self.canvas.t.reduced && self.changed.elapsed().as_millis() < 360 {
            changed = true;
        }
        if let Some(previews) = &mut self.previews
            && self.last_preview.elapsed().as_millis() >= 12
        {
            self.last_preview = Instant::now();
            let r = self.position;
            let visible = unsafe {
                IsWindowVisible(h) != 0
                    && IsIconic(h) == 0
                    && [(1, 1), (1, 3), (3, 1), (3, 3), (2, 2)]
                        .iter()
                        .any(|&(x, y)| {
                            let pt = POINT {
                                x: r.left + x * (r.right - r.left) / 4,
                                y: r.top + y * (r.bottom - r.top) / 4,
                            };
                            GetAncestor(WindowFromPoint(pt), GA_ROOT) == h
                        })
            };
            if visible {
                let single = self
                    .hover
                    .filter(|&id| id >= CHICKEN)
                    .and_then(|id| Engine::catalog().get((id - CHICKEN) as usize).map(|c| c.id));
                let reduced = self.canvas.t.reduced;
                let ready = previews.update(
                    self.opened.elapsed().as_secs_f32(),
                    if reduced { single } else { None },
                    reduced && single.is_none(),
                );
                changed |= ready;
                #[cfg(feature = "desktop-tests")]
                {
                    self.new_preview |= ready;
                }
            }
        }
        if changed {
            self.invalidate();
        }
        Ok(true)
    }
    pub fn origin(&self) -> POINT {
        let r = self.position;
        POINT {
            x: (r.left + r.right) / 2,
            y: (r.top + r.bottom) / 2,
        }
    }
}

impl Panel {
    pub fn cancel_capture(&mut self) {
        unsafe {
            if GetCapture() == self.window.0 {
                ReleaseCapture();
            }
        }
        self.pressed = None;
        self.drag = None;
        self.invalidate();
    }
    pub fn sliding(&self) -> bool {
        self.pressed == Some(SLIDER)
    }
    fn volume_at(&self, mut p: POINT) -> u16 {
        unsafe {
            ScreenToClient(self.window.0, &mut p);
        }
        VOLUME
            + ((p.x as f32 / self.scale - 16.) * 100. / 230.)
                .round()
                .clamp(0., 100.) as u16
    }
    /// Return a command, zero for a consumed message or None for normal dispatch.
    pub fn route(&mut self, msg: &MSG, s: &Settings) -> Option<u16> {
        let h = self.window.0;
        let id = self
            .controls
            .iter()
            .find(|c| c.window == msg.hwnd)
            .map(|c| c.id);
        if msg.hwnd != h && id.is_none() {
            return None;
        }
        unsafe {
            match msg.message {
                WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                    let Some(button) = id else {
                        let r = self.position;
                        if self.kind != PANEL && ((msg.pt.y - r.top) as f32) < TITLE * self.scale {
                            self.drag = Some((
                                (msg.pt.x - r.left) as f32 / self.scale,
                                (msg.pt.y - r.top) as f32 / self.scale,
                            ));
                            self.keyboard = false;
                            SetCapture(h);
                        }
                        return Some(0);
                    };
                    self.closing = false;
                    self.keyboard = false;
                    SetFocus(msg.hwnd);
                    SetCapture(h);
                    self.pressed = Some(button);
                    self.hover = Some(button);
                    self.invalidate();
                    if button == SLIDER {
                        return Some(self.volume_at(msg.pt));
                    }
                }
                WM_MOUSEWHEEL
                    if self.kind == PANEL && (id == Some(SLIDER) || self.hover == Some(SLIDER)) =>
                {
                    let delta = (msg.wParam >> 16) as i16;
                    let steps = delta as i32 * 5 / WHEEL_DELTA as i32;
                    if steps != 0 {
                        return Some(VOLUME + (s.volume as i32 + steps).clamp(0, 100) as u16);
                    }
                }
                WM_MOUSEMOVE if GetCapture() == h => {
                    if GetKeyState(VK_LBUTTON as _) >= 0 {
                        self.cancel_capture();
                        return Some(0);
                    }
                    if let Some((dx, dy)) = self.drag {
                        SetWindowPos(
                            h,
                            null_mut(),
                            msg.pt.x - (dx * self.scale).round() as i32,
                            msg.pt.y - (dy * self.scale).round() as i32,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                        GetWindowRect(h, &mut self.position);
                    }
                    if self.pressed == Some(SLIDER) {
                        return Some(self.volume_at(msg.pt));
                    }
                }
                WM_LBUTTONUP if GetCapture() == h => {
                    ReleaseCapture();
                    self.drag = None;
                    self.invalidate();
                    if let Some(button) = self.pressed.take() {
                        if button == SLIDER {
                            return Some(SAMPLE);
                        }
                        if WindowFromPoint(msg.pt) == GetDlgItem(h, button as _) {
                            return Some(button);
                        }
                    }
                }
                WM_SYSKEYDOWN if msg.wParam == VK_F4 as usize => {
                    self.close();
                }
                WM_KEYDOWN | WM_KEYUP => {
                    let key = msg.wParam as u16;
                    let down = msg.message == WM_KEYDOWN;
                    self.keyboard = true;
                    self.invalidate();
                    if key == VK_ESCAPE {
                        self.close();
                        return Some(0);
                    }
                    self.closing = false;
                    let index = self
                        .controls
                        .iter()
                        .position(|c| c.window == GetFocus())
                        .unwrap_or(0);
                    let target = self.controls.get(index)?.id;
                    if key == VK_RETURN || key == VK_SPACE {
                        if down {
                            self.pressed = Some(target);
                        } else if self.pressed.take() == Some(target) {
                            return Some(if target == SLIDER { SAMPLE } else { target });
                        }
                        return Some(0);
                    }
                    if !down {
                        return Some(if target == SLIDER && matches!(key, VK_LEFT | VK_RIGHT) {
                            SAMPLE
                        } else {
                            0
                        });
                    }
                    if target == SLIDER {
                        match key {
                            VK_HOME => return Some(VOLUME),
                            VK_END => return Some(VOLUME + 100),
                            VK_PRIOR => return Some(VOLUME + s.volume.saturating_sub(10) as u16),
                            VK_NEXT => return Some(VOLUME + (s.volume + 10).min(100) as u16),
                            _ => {}
                        }
                    }
                    if target == SLIDER && matches!(key, VK_LEFT | VK_RIGHT) {
                        return Some(
                            VOLUME
                                + if key == VK_LEFT {
                                    s.volume.saturating_sub(5)
                                } else {
                                    (s.volume + 5).min(100)
                                } as u16,
                        );
                    }
                    let stride = if self.kind == PICK { 3 } else { 1 };
                    let delta = match key {
                        VK_TAB if GetKeyState(VK_SHIFT as i32) < 0 => -1,
                        VK_TAB | VK_RIGHT => 1,
                        VK_LEFT => -1,
                        VK_UP => -stride,
                        VK_DOWN => stride,
                        _ => return None,
                    };
                    let next = if self.kind == PICK && target >= CHICKEN && key != VK_TAB {
                        self.grid.adjacent(index, delta)?
                    } else {
                        (index as i32 + delta).rem_euclid(self.controls.len() as i32) as usize
                    };
                    SetFocus(self.controls[next].window);
                }
                _ => return None,
            }
        }
        Some(0)
    }
}
