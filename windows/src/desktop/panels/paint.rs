use super::*;

impl Panel {
    pub fn paint(&mut self, s: &Settings) -> Result<()> {
        unsafe {
            #[cfg(feature = "desktop-tests")]
            let start = Instant::now();
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(self.window.0, &mut ps);
            // A Direct2D target can be lost during a display change.
            // Recreate it and retry once within this paint transaction.
            let result = self.draw(dc, s).or_else(|_| {
                self.canvas = Canvas::new(self.canvas.t)?;
                self.draw(dc, s)
            });
            EndPaint(self.window.0, &ps);
            #[cfg(feature = "desktop-tests")]
            if result.is_ok() && std::mem::take(&mut self.new_preview) {
                profile::record(
                    "preview",
                    start,
                    self.previews.as_ref().map_or(0, |p| p.side),
                    self.previews
                        .as_ref()
                        .map_or(0, |p| p.cost.as_micros() as u64),
                );
            }
            #[cfg(feature = "desktop-tests")]
            SetWindowLongPtrW(
                self.window.0,
                GWLP_USERDATA,
                GetWindowLongPtrW(self.window.0, GWLP_USERDATA) + 1,
            );
            result
        }
    }
    pub fn draw(&self, dc: HDC, s: &Settings) -> Result<()> {
        let mut r = RECT::default();
        unsafe {
            check(
                GetClientRect(self.window.0, &mut r),
                "Reading the panel size",
            )?;
        }
        let (width, height) = self.dimensions();
        let scale = libm::fminf(
            self.scale,
            libm::fminf(r.right as f32 / width, r.bottom as f32 / height),
        );
        if scale <= 0. {
            return Ok(());
        }
        let c = &self.canvas;
        let t = c.t;
        c.draw(dc, r.right, r.bottom, scale, || {
            let focused = unsafe { GetFocus() };
            c.border(inset(rect(0., 0., width, height), 0.5), 0., t.line, 1.);
            if self.kind != PANEL {
                let title = if self.kind == PICK {
                    "Pick a chicken"
                } else {
                    "About Floxxy"
                };
                c.label(
                    title,
                    rect(14., 0., width - 64., TITLE),
                    13,
                    true,
                    LEFT,
                    t.ink,
                )?;
            }
            if self.kind == PICK {
                for (i, name) in ["Hen", "Rooster", "Chick"].iter().enumerate() {
                    c.label(
                        name,
                        rect(tile(i).left, TITLE, 104., 22.),
                        12,
                        true,
                        CENTER,
                        t.secondary,
                    )?;
                }
                for (i, breed) in self.grid.breeds.iter().enumerate() {
                    c.label(
                        breed,
                        rect(14., tile(i * 3).top, 118., 120.),
                        13,
                        true,
                        LEFT,
                        t.ink,
                    )?;
                    if i > 0 {
                        c.fill(rect(14., tile(i * 3).top - 2., 450., 1.), 0., t.line);
                    }
                }
                if !self.grid.cells.is_empty() {
                    c.fill(self.plate(), 12., t.plate);
                }
            } else if self.kind == ABOUT {
                self.image(s.chicken, rect(97., TITLE + 4., 92., 92.))?;
                c.label(
                    "Floxxy",
                    rect(0., TITLE + 102., 286., 28.),
                    22,
                    true,
                    CENTER,
                    t.ink,
                )?;
                c.label(
                    &format!("Version {}", env!("CARGO_PKG_VERSION")),
                    rect(0., TITLE + 132., 286., 20.),
                    13,
                    false,
                    CENTER,
                    t.secondary,
                )?;
                c.label(
                    "Made by reymar.app",
                    rect(0., TITLE + 158., 286., 24.),
                    13,
                    false,
                    CENTER,
                    t.ink,
                )?;
            } else {
                c.fill(rect(14., 71., 234., 1.), 0., t.line);
                c.fill(rect(14., startup_y() + 39., 234., 1.), 0., t.line);
                c.label("Size", rect(16., 111., 120., 34.), 13, false, LEFT, t.ink)?;
                c.fill(rect(150., 113., 97., 30.), 7., t.plate);
            }
            for control in &self.controls {
                let id = control.id;
                let hover = self.hover == Some(id);
                let down = self.pressed == Some(id) && (hover || self.keyboard);
                let r = control.r;
                let body = if down { inset(r, 1.5) } else { r };
                let selected = match id {
                    SMALL => s.size == Size::Small,
                    MEDIUM => s.size == Size::Medium,
                    LARGE => s.size == Size::Large,
                    CHICKEN.. => self.selected == (id - CHICKEN) as usize,
                    _ => false,
                };
                if id != SLIDER {
                    let bg = if down && !t.high {
                        Some(t.line)
                    } else if hover && !selected {
                        Some(t.hover)
                    } else if selected && id < CHICKEN && t.dark && !t.high {
                        Some(0x67686b)
                    } else if (self.kind == ABOUT && id != CLOSE) || (selected && id < CHICKEN) {
                        Some(t.button)
                    } else {
                        None
                    };
                    if let Some(bg) = bg {
                        c.fill(body, if id >= CHICKEN { 12. } else { 6. }, bg);
                    }
                    if t.high || (self.kind == ABOUT && id != CLOSE) {
                        c.border(body, 6., t.line, 1.);
                    }
                }
                match id {
                    CLOSE => c.label("×", body, 19, false, CENTER, t.ink)?,
                    CHICKEN.. => {
                        let Some(item) = Engine::catalog().get((id - CHICKEN) as usize) else {
                            continue;
                        };
                        let mid = (body.left + body.right) * 0.5;
                        let y = body.top + 6.;
                        let size = if down { 74. } else { 78. };
                        self.image(item.id, rect(mid - size / 2., y, size, size))?;
                        let width = (item.name.chars().count() * 7 + 20).max(48) as f32;
                        let pill = rect(mid - width / 2., body.bottom - 30., width, 22.);
                        if selected {
                            c.fill(pill, 11., t.accent);
                        }
                        c.label(
                            item.name,
                            pill,
                            13,
                            selected,
                            CENTER,
                            if selected { t.selected_text } else { t.ink },
                        )?;
                    }
                    SLIDER => {
                        let x = 16. + 230. * s.volume as f32 / 100.;
                        c.fill(rect(16., 51., 230., 4.), 2., t.line);
                        c.fill(rect(16., 51., x - 16., 4.), 2., t.ink);
                        c.fill(
                            rect(x - 8., 45., 16., 16.),
                            8.,
                            if t.high { t.paper } else { 0xffffff },
                        );
                        c.border(
                            rect(x - 8., 45., 16., 16.),
                            8.,
                            if t.high { t.ink } else { t.line },
                            1.,
                        );
                    }
                    SMALL | MEDIUM | LARGE => {
                        c.label(
                            ["S", "M", "L"][(id - SMALL) as usize],
                            body,
                            13,
                            selected,
                            CENTER,
                            t.ink,
                        )?;
                        if selected && t.high {
                            c.border(body, 5., t.ink, 2.);
                        }
                    }
                    _ if let Some(&(_, label, _)) = LINKS.iter().find(|link| link.0 == id) => {
                        c.label(label, body, 13, true, CENTER, t.ink)?
                    }
                    _ => {
                        let row = rect(
                            body.left + 10.,
                            body.top,
                            body.right - body.left - 20.,
                            body.bottom - body.top,
                        );
                        let label = match id {
                            SOUNDS => "Sounds",
                            PICK => "Pick a chicken…",
                            PAUSE if s.paused => "✓ Pause",
                            PAUSE => "Pause",
                            SCREENSHOTS => "Show in screenshots",
                            STARTUP => "Start with Windows",
                            ABOUT => "About Floxxy",
                            _ => "Quit",
                        };
                        c.label(label, row, 13, false, LEFT, t.ink)?;
                        let switch = match id {
                            SOUNDS => Some(s.sounds),
                            SCREENSHOTS => Some(s.screenshots),
                            STARTUP => Some(s.startup),
                            _ => None,
                        };
                        if let Some(on) = switch {
                            let x = row.right - 36.;
                            let y = row.top + 7.;
                            c.fill(rect(x, y, 36., 20.), 10., if on { t.accent } else { t.off });
                            c.fill(
                                rect(x + if on { 18. } else { 2. }, y + 2., 16., 16.),
                                8.,
                                if t.high && !on {
                                    t.paper
                                } else {
                                    t.selected_text
                                },
                            );
                        }
                        if id == PICK {
                            c.label(
                                Engine::catalog().get(self.selected).map_or("", |c| c.name),
                                row,
                                13,
                                false,
                                RIGHT,
                                t.secondary,
                            )?;
                        }
                        if id == PAUSE {
                            c.label(
                                if self.hotkey {
                                    "Ctrl+Alt+Shift+F"
                                } else {
                                    "Shortcut unavailable"
                                },
                                row,
                                12,
                                false,
                                RIGHT,
                                t.secondary,
                            )?;
                        }
                    }
                }
                if self.keyboard && focused == control.window {
                    c.border(inset(r, 1.), 6., t.ink, 2.);
                }
            }
            Ok(())
        })
    }
    fn image(&self, id: ChickenId, r: BoxF) -> Result<()> {
        if let Some(p) = &self.previews
            && let Some(pixels) = p.get(id)
        {
            self.canvas.picture(r, pixels, p.side)?;
        }
        Ok(())
    }
}
