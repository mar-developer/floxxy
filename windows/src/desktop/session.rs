use super::*;
use panels::{PANEL, SAMPLE};

pub struct App {
    host: HWND,
    hotkey: bool,
    settings: Settings,
    file: Option<PathBuf>,
    output: Option<PathBuf>,
    engine: Engine,
    screens: Vec<Screen>,
    overlays: display::Stack,
    audio: audio::Audio,
    panel: Option<Panel>,

    gate: crate::refresh::Gate,
    rates: display::Rates,
    last: Instant,
    next: Instant,
    animate: bool,
    events: Events,
    last_pointer: Option<Point>,
    hold: bool,
    refresh_at: Option<Instant>,
    retry_input: Option<Instant>,
    recovery: Failures,
    tray_dismissed: Option<Instant>,
    save_volume: Option<Instant>,
}

impl App {
    pub fn new(host: HWND, hotkey: bool, output: Option<PathBuf>, test: bool) -> Result<Self> {
        let file = if test {
            Some(env::temp_dir().join(format!("floxxy-self-{}.txt", std::process::id())))
        } else {
            #[cfg(feature = "store")]
            let path = startup::store_settings().ok();
            #[cfg(not(feature = "store"))]
            let path = Some(settings_file()?);
            path
        };
        let mut settings = file.as_deref().map(Settings::load).unwrap_or_default();
        // Windows owns the startup choice, even when importing older settings.
        settings.startup = startup_enabled();
        let mut engine = Engine::new(Config {
            seed: if test || output.is_some() || cfg!(feature = "desktop-tests") {
                1
            } else {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos() as u64
            },
            pixel_order: PixelOrder::Bgra,
        });
        settings.apply(&mut engine);
        let retry_input = display::register_mouse(host, false)
            .is_err()
            .then(Instant::now);
        if test && retry_input.is_some() {
            return Err("Couldn’t listen for mouse input.".into());
        }
        let (screens, rates) = display::monitors().unwrap_or_default();
        let start = Instant::now();
        Ok(Self {
            host,
            hotkey,
            settings,
            file,
            output,
            engine,
            refresh_at: screens.is_empty().then(Instant::now),
            screens,
            retry_input,
            recovery: Failures::default(),
            tray_dismissed: None,
            save_volume: None,
            overlays: display::Stack::new(settings.screenshots),
            audio: audio::Audio::new(),
            panel: None,

            gate: Default::default(),
            rates,
            last: start,
            next: start,
            animate: false,
            events: Events::default(),
            last_pointer: None,
            hold: false,
        })
    }
    fn settings_path(&self) -> Result<&Path> {
        self.file
            .as_deref()
            .ok_or_else(|| "The settings folder is unavailable.".into())
    }

    fn save_settings(&self) -> Result<()> {
        self.settings.save(self.settings_path()?)?;
        Ok(())
    }

    pub fn self_test(&mut self) -> Result<()> {
        if self.screens.is_empty() {
            return Err("No monitors enumerated.".into());
        }
        if !self.hotkey {
            return Err("Hotkey unavailable.".into());
        }

        display::check_stack()?;
        let file = self.settings_path()?;
        self.settings.save(file)?;
        let restored = Settings::load(file);
        fs::remove_file(file)?;
        if restored != self.settings {
            return Err("Settings did not round-trip.".into());
        }
        let canvas = display::Bitmap::new(1024, 768)?;
        for kind in [PANEL, PICK, ABOUT] {
            let panel = Panel::new(
                kind,
                self.host,
                POINT::default(),
                &self.settings,
                self.hotkey,
                false,
            )?;
            panel.draw(canvas.dc, &self.settings)?;
        }
        self.settings.sounds = false;
        self.settings.paused = false;
        self.settings.apply(&mut self.engine);
        self.events.record(1, 0.5);
        self.tick(false, None)?;
        if self.overlays.is_empty() {
            return Err("No picture after stepping.".into());
        }
        self.settings.paused = true;
        self.settings.apply(&mut self.engine);
        self.tick(false, None)?;
        if !self.overlays.is_empty() {
            return Err("Pause left a picture behind.".into());
        }
        println!(
            "PASS. {} monitor(s), {} previews, About, menu, hotkey, settings, input, hidden layered picture and pause.",
            self.screens.len(),
            Engine::catalog().len()
        );
        Ok(())
    }

    fn tick(&mut self, show: bool, _refresh: Option<u64>) -> Result<()> {
        let Some(pointer) = display::pointer() else {
            // An inaccessible input desktop (e.g. UAC) isn't a reason to exit.
            self.recovery.clear();
            self.animate = false;
            self.next = Instant::now() + Duration::from_millis(250);
            return Ok(());
        };
        self.last_pointer = Some(pointer);
        let held = display::held();
        let now = Instant::now();
        let input = self.events.input(
            (now - self.last).as_secs_f32(),
            pointer,
            held,
            &self.screens,
        );
        self.last = now;
        let step = self.engine.step(&input);
        #[cfg(feature = "desktop-tests")]
        unsafe {
            SetWindowLongPtrW(
                self.host,
                GWLP_USERDATA,
                GetWindowLongPtrW(self.host, GWLP_USERDATA) + 1,
            );
        }
        self.animate = !self.settings.paused && step.next_in <= 1. / 60.;
        self.next = now + Duration::from_secs_f32(step.next_in.clamp(0., 0.1));
        let pictures = (0..self.engine.picture_count()).map(|i| self.engine.picture(i));
        let above = self
            .panel
            .as_ref()
            .map(|p| p.window.0)
            .filter(|&h| unsafe { GetForegroundWindow() == h })
            .unwrap_or(HWND_TOPMOST);
        self.overlays.show(pictures, show, above, now)?;
        #[cfg(feature = "desktop-tests")]
        profile::record("step", now, 0, _refresh.unwrap_or_default());
        self.recovery.clear();
        self.engine
            .drain_cues(|cue| self.audio.play(cue, &self.settings));
        if let Some(dir) = &self.output {
            if input.pressed.0 != 0 {
                fs::write(dir.join("press.txt"), input.pressed.0.to_string())?;
            }
            if input.scroll != 0. {
                fs::write(dir.join("wheel.txt"), input.scroll.to_string())?;
            }
            if self.engine.picture_count() > 0 {
                let p = self.engine.picture(0);
                let b = Bounds::from(&p);
                if p.changed || !dir.join("picture.bgra").exists() {
                    let mut pixels = vec![0; b.w as usize * b.h as usize * 4];
                    crate::raster::copy_picture(&p, b.w as _, b.h as _, &mut pixels)?;
                    fs::write(dir.join("picture.bgra"), pixels)?;
                }
                let snapshot = format!(
                    "{} {} {} {} {} {} {} {}",
                    b.x, b.y, b.w, b.h, pointer.x, pointer.y, step.next_in, self.hotkey
                );
                fs::write(dir.join("frame.tmp"), snapshot)?;
                fs::rename(dir.join("frame.tmp"), dir.join("frame.txt"))?;
            }
        }
        Ok(())
    }

    fn command(&mut self, id: u16) -> Result<bool> {
        let s = &mut self.settings;
        match id {
            SOUNDS => s.sounds = !s.sounds,
            VOLUME..=200 => {
                s.volume = (id - VOLUME) as u8;
                self.save_volume = Some(Instant::now() + Duration::from_millis(250));
            }
            SMALL => s.size = Size::Small,
            MEDIUM => s.size = Size::Medium,
            LARGE => s.size = Size::Large,
            PAUSE => s.paused = !s.paused,
            SCREENSHOTS if display::can_exclude_from_capture() => {
                s.screenshots = !s.screenshots;
                self.overlays.set_screenshots(s.screenshots);
            }
            STARTUP => {
                if let Err(e) = startup(!s.startup) {
                    notify_error(&format!("Couldn’t change Start with Windows. {e}"));
                    return Ok(true);
                }
                s.startup = !s.startup;
            }
            QUIT => return Ok(false),
            panels::CLOSE => {
                if let Some(panel) = self.panel.as_mut() {
                    panel.close();
                }
                return Ok(true);
            }
            SAMPLE => {
                self.audio.play(
                    Cue {
                        sound: Sound::Cluck,
                        gain: 1.,
                    },
                    s,
                );
            }
            PICK | ABOUT => {
                let origin = self.panel.as_ref().map(Panel::origin).unwrap_or_else(|| {
                    let mut p = POINT::default();
                    unsafe {
                        GetCursorPos(&mut p);
                    }
                    p
                });
                self.open_panel(id, origin);
                return Ok(true);
            }
            _ if let Some(&(_, _, url)) = LINKS.iter().find(|link| link.0 == id) => {
                if unsafe {
                    ShellExecuteW(self.host, w!("open"), url, null(), null(), SW_SHOWNORMAL)
                } as isize
                    <= 32
                {
                    notify_error("Windows couldn’t open your browser.");
                }
                return Ok(true);
            }
            CHICKEN.. => {
                if let Some(info) = Engine::catalog().get((id - CHICKEN) as usize) {
                    s.chicken = info.id;
                }
            }
            _ => return Ok(true),
        }
        s.apply(&mut self.engine);
        self.audio.level(s);
        if id == PAUSE {
            self.retry_input = display::register_mouse(self.host, s.paused)
                .err()
                .map(|_| Instant::now());
        }
        if let Some(panel) = &mut self.panel {
            panel.sync(s);
        }
        if (VOLUME..=200).contains(&id) {
            return Ok(true);
        }
        if id != PAUSE {
            self.save_volume = None;
            if let Err(e) = self.save_settings() {
                notify_error(&format!("Couldn’t save your settings. {e}"));
            }
        }
        // Batch commands and raw packets into one step at the next refresh.
        if self.settings.paused {
            self.overlays.clear();
            self.events = Events::default();
            self.animate = false;
        } else {
            self.next = Instant::now();
        }
        Ok(true)
    }

    fn open_panel(&mut self, kind: u16, origin: POINT) {
        match Panel::new(kind, self.host, origin, &self.settings, self.hotkey, true) {
            Ok(panel) => self.panel = Some(panel),
            Err(e) => notify_error(&format!("Couldn’t open that window. {e}")),
        }
    }
    fn process(&mut self, tray: &mut Tray) -> Result<bool> {
        let mut msg = MSG::default();
        // Bound each batch so a fast mouse can't starve drawing.
        for _ in 0..512 {
            unsafe {
                if PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) == 0 {
                    break;
                }
                if msg.message == WM_QUIT {
                    return Ok(false);
                }
                if let Some(panel) = &mut self.panel {
                    if msg.hwnd == panel.window.0 && msg.message == WM_PAINT {
                        if panel.paint(&self.settings).is_err() {
                            self.panel = None;
                        }
                        continue;
                    }
                    if let Some(id) = panel.route(&msg, &self.settings) {
                        if id != 0 && !self.command(id)? {
                            return Ok(false);
                        }
                        continue;
                    }
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let pending = QUEUE.with(|q| q.take());
        let now = Instant::now();
        if pending.refresh || self.refresh_at.is_some_and(|t| now >= t) {
            match display::monitors() {
                Ok((list, rates)) if !list.is_empty() => {
                    self.rates = rates;
                    self.screens = list;
                    self.refresh_at = None;
                }
                _ => self.refresh_at = Some(now + Duration::from_millis(300)),
            }
        }
        if self.retry_input.is_some_and(|t| now >= t) {
            self.retry_input = display::register_mouse(self.host, self.settings.paused)
                .err()
                .map(|_| now + Duration::from_secs(1));
        }
        if !self.settings.paused {
            self.events.merge(pending.events);
        }
        for (h, msg, w, l) in pending.messages {
            let is_panel = self.panel.as_ref().is_some_and(|p| p.window.0 == h);
            let id = match msg {
                HOLD_FRAME if h == self.host && self.output.is_some() => {
                    // Hold the actual last frame still for a screen capture.
                    // Mouse packets continue to accumulate until release.
                    self.hold = w != 0;
                    let marker = self.output.as_ref().unwrap().join("holding");
                    if self.hold {
                        fs::write(marker, [])?;
                    } else {
                        fs::remove_file(marker)?;
                        self.next = Instant::now();
                    }
                    continue;
                }
                WM_CLOSE if h == self.host => QUIT,
                WM_CLOSE if is_panel => {
                    self.panel.as_mut().unwrap().close();
                    continue;
                }
                WM_ACTIVATE if is_panel => {
                    if w as u16 == WA_INACTIVE as u16 {
                        let panel = self.panel.as_mut().unwrap();
                        panel.cancel_capture();
                        if panel.kind != PANEL || panel.closing {
                            continue;
                        }
                        self.tray_dismissed = Some(now);
                        self.panel.as_mut().unwrap().close();
                    }
                    continue;
                }
                WM_DPICHANGED | WM_THEMECHANGED | WM_SETTINGCHANGE if is_panel => {
                    if self
                        .panel
                        .as_mut()
                        .unwrap()
                        .layout(false, &self.settings)
                        .is_err()
                    {
                        self.panel = None;
                    }
                    continue;
                }
                WM_HSCROLL if is_panel => {
                    VOLUME
                        + unsafe {
                            SendMessageW(
                                GetDlgItem(h, panels::SLIDER.into()),
                                WM_USER, // TBM_GETPOS
                                0,
                                0,
                            )
                        } as u16
                }
                WM_THEMECHANGED | WM_SETTINGCHANGE | WM_DISPLAYCHANGE | WM_DPICHANGED
                    if h == self.host =>
                {
                    tray.refresh();
                    continue;
                }
                WM_HOTKEY => PAUSE,
                REOPEN if h == self.host => {
                    // Reopening from Start resumes the chicken. Browsing the
                    // picker from the tray should leave a deliberate pause alone.
                    if self.settings.paused {
                        self.command(PAUSE)?;
                    }
                    PICK
                }
                WM_COMMAND if is_panel || h == self.host => w as u16,
                TRAY if matches!(l as u16 as u32, WM_CONTEXTMENU | NIN_SELECT)
                    || l as u16 as u32 == NIN_SELECT + 1 =>
                {
                    // Explorer takes focus on press, then sends NIN_SELECT on
                    // release. Treat these as one dismissal, even after fade-out.
                    if self
                        .tray_dismissed
                        .take()
                        .is_some_and(|t| now.duration_since(t) < Duration::from_millis(300))
                    {
                        continue;
                    }
                    self.settings.startup = startup_enabled();
                    let anchor = POINT {
                        x: w as i16 as _,
                        y: (w >> 16) as i16 as _,
                    };
                    if self
                        .panel
                        .as_ref()
                        .is_some_and(|p| p.kind == PANEL && !p.closing)
                    {
                        self.panel.as_mut().unwrap().close();
                    } else {
                        self.open_panel(PANEL, anchor);
                    }
                    continue;
                }
                _ if h == self.host && (msg == WM_TIMER || TASKBAR.with(|id| *id == msg)) => {
                    tray.refresh();
                    if let Some(dir) = &self.output
                        && msg != WM_TIMER
                    {
                        fs::write(dir.join("taskbar.txt"), "refreshed")?;
                    }
                    continue;
                }
                _ => continue,
            };
            if !self.command(id)? {
                return Ok(false);
            }
        }
        if let Some(panel) = &mut self.panel
            && !panel.update().unwrap_or(false)
        {
            self.panel = None;
        }
        if self.save_volume.is_some_and(|t| Instant::now() >= t)
            && !self.panel.as_ref().is_some_and(Panel::sliding)
        {
            // Wheel, native trackbar notifications and assistive clients
            // don't necessarily send a matching release.
            self.command(SAMPLE)?;
        }
        if !self.hold
            && !self.settings.paused
            && (self.animate
                || pending.wake
                || pending.refresh
                || Instant::now() >= self.next
                || display::pointer().is_some_and(|p| Some(p) != self.last_pointer))
        {
            // Keep the request and accumulated button edges if another
            // packet wakes this loop before the desktop has refreshed.
            self.animate = true;
            let refresh = display::refresh_number();
            let period = self.rates.for_stack(&self.overlays);
            if self
                .gate
                .admit(Instant::now(), refresh, period, self.rates.primary)
            {
                self.tick(true, refresh)?;
            }
        }
        Ok(true)
    }

    pub fn run(&mut self, tray: &mut Tray) -> Result<()> {
        loop {
            match self.process(tray) {
                Ok(false) => break,
                Ok(true) => {
                    if self.settings.paused {
                        self.recovery.clear();
                    }
                }
                Err(error) => {
                    // Screen transitions and temporarily exhausted GDI resources
                    // should lose a frame, not the user's running session.
                    let now = Instant::now();
                    if self.recovery.prolonged(now) {
                        return Err(error);
                    }
                    self.overlays.clear();
                    self.animate = false;
                    self.next = now + Duration::from_millis(100);
                    self.refresh_at = Some(self.next);
                }
            }
            // Pace active frames with the compositor. On a non-composited
            // desktop fall back to the core deadline and an interruptible wait.
            if self.animate && !self.hold {
                let before = Instant::now();
                if unsafe { DwmFlush() } >= 0 && before.elapsed() >= Duration::from_millis(1) {
                    continue;
                }
                self.next = (self.last + self.rates.for_stack(&self.overlays))
                    .max(before + Duration::from_millis(1));
            }
            let timeout = if self.settings.paused || self.hold {
                INFINITE
            } else {
                // Injected absolute moves can change GetCursorPos without a
                // raw packet. Only sample position on this fallback timeout;
                // a stationary pointer never shortens the core's rest.
                let wait = self.next.saturating_duration_since(Instant::now());
                let limit = if self.retry_input.is_some() { 32 } else { 100 };
                wait.as_nanos().div_ceil(1_000_000).min(limit) as u32
            };
            let timeout = if self.refresh_at.is_some() || self.retry_input.is_some() {
                timeout.min(300)
            } else {
                timeout
            };
            let timeout = if self.panel.is_some() {
                timeout.min(16)
            } else {
                timeout
            };
            let timeout = if self.save_volume.is_some() {
                timeout.min(100)
            } else {
                timeout
            };
            if QUEUE.with_borrow(|q| !q.messages.is_empty() || q.wake || q.refresh) {
                continue;
            }
            unsafe {
                if MsgWaitForMultipleObjectsEx(0, null(), timeout, QS_ALLINPUT, MWMO_INPUTAVAILABLE)
                    == WAIT_FAILED
                {
                    // A driver or desktop transition can invalidate a wait.
                    // Poll at low frequency until message waits resume.
                    std::thread::sleep(Duration::from_millis(32));
                }
            }
        }
        if self.save_volume.take().is_some()
            && let Err(e) = self.save_settings()
        {
            report_error(&format!("Couldn’t save your settings. {e}"));
        }
        Ok(())
    }
}
