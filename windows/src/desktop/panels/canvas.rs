//! Direct2D draws into a top-down premultiplied DIB. DirectWrite uses
//! grayscale antialiasing for text over a backdrop.
use super::*;
use windows::UI::ViewManagement::{AccessibilitySettings, UIColorType, UISettings};
use windows::Win32::Graphics::{
    Direct2D::{Common::*, *},
    DirectWrite::*,
    Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
};
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows_sys::Win32::UI::Controls::MARGINS;

pub type BoxF = D2D_RECT_F;
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> BoxF {
    BoxF {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
pub fn inset(r: BoxF, n: f32) -> BoxF {
    BoxF {
        left: r.left + n,
        right: r.right - n,
        top: r.top + n,
        bottom: r.bottom - n,
    }
}
pub const CENTER: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_CENTER;
pub const LEFT: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_LEADING;
pub const RIGHT: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_TRAILING;
const FORMAT: D2D1_PIXEL_FORMAT = D2D1_PIXEL_FORMAT {
    format: DXGI_FORMAT_B8G8R8A8_UNORM,
    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
};
fn color(rgb: u32, a: f32) -> D2D1_COLOR_F {
    let c = |n: u32| ((rgb >> n) & 255) as f32 / 255.;
    D2D1_COLOR_F {
        r: c(16),
        g: c(8),
        b: c(0),
        a,
    }
}
#[derive(Clone, Copy)]
pub struct Theme {
    pub paper: u32,
    pub ink: u32,
    pub secondary: u32,
    pub line: u32,
    pub hover: u32,
    pub plate: u32,
    pub button: u32,
    pub accent: u32,
    pub off: u32,
    pub selected_text: u32,
    pub high: bool,
    pub dark: bool,
    pub reduced: bool,
    pub glass: bool,
    pub text_scale: f32,
}
fn system(index: i32) -> u32 {
    unsafe { GetSysColor(index).swap_bytes() >> 8 }
}
impl Theme {
    pub fn read() -> Self {
        let ui = UISettings::new().ok();
        let high = AccessibilitySettings::new()
            .and_then(|a| a.HighContrast())
            .unwrap_or_else(|_| {
                let mut hc = HIGHCONTRASTW {
                    cbSize: size_of::<HIGHCONTRASTW>() as _,
                    ..Default::default()
                };
                unsafe {
                    SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, (&raw mut hc).cast(), 0)
                        != 0
                        && hc.dwFlags & HCF_HIGHCONTRASTON != 0
                }
            });
        let mut dark = ui
            .as_ref()
            .and_then(|u| u.GetColorValue(UIColorType::Background).ok())
            .is_some_and(|c| c.R < 128);
        if cfg!(feature = "desktop-tests")
            && let Ok(theme) = env::var("DESKTOP_TEST_THEME")
        {
            dark = theme == "dark";
        }
        let reduced = !ui
            .as_ref()
            .and_then(|u| u.AnimationsEnabled().ok())
            .unwrap_or(true);
        #[cfg(feature = "desktop-tests")]
        let reduced = reduced && env::var_os("DESKTOP_TEST_ANIMATE").is_none();
        let glass = !high
            && ui
                .as_ref()
                .and_then(|u| u.AdvancedEffectsEnabled().ok())
                .unwrap_or(false);
        let text_scale = ui.and_then(|u| u.TextScaleFactor().ok()).unwrap_or(1.) as f32;
        let choose = |light, dark_color| if dark { dark_color } else { light };
        let mut t = Self {
            paper: choose(0xf5f4f1, 0x232427),
            ink: choose(0x1b1b1a, 0xf3f2ee),
            secondary: choose(0x505050, 0xc8c8c8),
            line: choose(0xd9d8d5, 0x48494b),
            hover: choose(0xeae9e6, 0x333437),
            plate: choose(0xdeddda, 0x414245),
            button: choose(0xfffefd, 0x3e3f42),
            accent: 0xc8372b,
            off: choose(0x808080, 0x858585),
            selected_text: 0xffffff,
            high,
            dark,
            reduced,
            glass,
            text_scale,
        };
        if high {
            t.paper = system(COLOR_WINDOW);
            t.ink = system(COLOR_WINDOWTEXT);
            t.secondary = t.ink;
            t.line = t.ink;
            t.off = t.ink;
            t.plate = system(COLOR_BTNFACE);
            t.hover = t.plate;
            t.button = t.plate;
            t.accent = system(COLOR_HIGHLIGHT);
            t.selected_text = system(COLOR_HIGHLIGHTTEXT);
        }
        t
    }
    pub fn apply(&mut self, h: HWND) {
        let attr = |key: i32, value: i32| unsafe {
            DwmSetWindowAttribute(h, key as _, (&raw const value).cast(), 4) >= 0
        };
        attr(DWMWA_USE_IMMERSIVE_DARK_MODE, self.dark as _);
        attr(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND);
        // Request the same Desktop Acrylic sheet on all three surfaces.
        // Unsupported attributes, disabled effects and high contrast use solid.
        self.glass = self.glass
            && attr(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW)
            && unsafe {
                DwmExtendFrameIntoClientArea(
                    h,
                    &MARGINS {
                        cxLeftWidth: -1,
                        ..Default::default()
                    },
                ) >= 0
            };
        // Maintain contrast for small type even if the material behind
        // our tint is pure black in light mode, or white in dark mode.
        if self.glass {
            self.secondary = if self.dark { 0xe7e7e7 } else { 0x393939 };
        }
        #[cfg(feature = "desktop-tests")]
        if let Ok(dir) = env::var("DESKTOP_CAPTURE")
            && profile::scale().is_none()
        {
            let _ = fs::write(
                Path::new(&dir).join(format!(
                    "theme-{}.txt",
                    if self.dark { "dark" } else { "light" }
                )),
                format!(
                    "Backdrop accepted {}. High contrast {}. Reduced motion {}. Text scale {}.",
                    self.glass, self.high, self.reduced, self.text_scale
                ),
            );
        }
        if !self.glass {
            attr(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_NONE);
            unsafe {
                DwmExtendFrameIntoClientArea(h, &MARGINS::default());
            }
        }
    }
}

pub struct Canvas {
    target: ID2D1DCRenderTarget,
    text: IDWriteFactory,
    font_cache: std::cell::RefCell<BTreeMap<(u32, bool), IDWriteTextFormat>>,
    brush: ID2D1SolidColorBrush,
    pub t: Theme,
}
impl Canvas {
    pub fn new(t: Theme) -> Result<Self> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                pixelFormat: FORMAT,
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                ..Default::default()
            })?;
            let brush = target.CreateSolidColorBrush(&color(0, 1.), None)?;
            let text = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            Ok(Self {
                target,
                text,
                brush,
                t,
                font_cache: Default::default(),
            })
        }
    }
    pub fn draw(
        &self,
        dc: HDC,
        w: i32,
        h: i32,
        scale: f32,
        paint: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let bitmap = display::Bitmap::new(w, h)?;
        unsafe {
            self.target.BindDC(
                windows::Win32::Graphics::Gdi::HDC(bitmap.dc),
                &windows::Win32::Foundation::RECT {
                    right: w,
                    bottom: h,
                    ..Default::default()
                },
            )?;
            self.target.SetDpi(96. * scale, 96. * scale);
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.target.BeginDraw();
            self.target.Clear(Some(&color(
                self.t.paper,
                if self.t.glass { 0.70 } else { 1. },
            )));
            let result = paint();
            self.target.EndDraw(None, None)?;
            result?;
            check(
                BitBlt(dc, 0, 0, w, h, bitmap.dc, 0, 0, SRCCOPY),
                "Painting Floxxy",
            )
        }
    }
    fn brush(&self, rgb: u32) -> &ID2D1SolidColorBrush {
        unsafe {
            self.brush.SetColor(&color(rgb, 1.));
        }
        &self.brush
    }
    pub fn fill(&self, r: BoxF, radius: f32, rgb: u32) {
        unsafe {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: radius,
                    radiusY: radius,
                },
                self.brush(rgb),
            );
        }
    }
    pub fn border(&self, r: BoxF, radius: f32, rgb: u32, width: f32) {
        unsafe {
            self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: radius,
                    radiusY: radius,
                },
                self.brush(rgb),
                width,
                None,
            );
        }
    }
    pub fn label(
        &self,
        s: &str,
        r: BoxF,
        size: u32,
        bold: bool,
        align: DWRITE_TEXT_ALIGNMENT,
        rgb: u32,
    ) -> Result<()> {
        unsafe {
            let mut fonts = self.font_cache.borrow_mut();
            let f = match fonts.entry((size, bold)) {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => {
                    let f = self.text.CreateTextFormat(
                        windows::core::w!("Segoe UI"),
                        None,
                        if bold {
                            DWRITE_FONT_WEIGHT_SEMI_BOLD
                        } else {
                            DWRITE_FONT_WEIGHT_NORMAL
                        },
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        size as f32,
                        windows::core::w!("en-US"),
                    )?;
                    f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                    e.insert(f)
                }
            };
            f.SetTextAlignment(align)?;
            self.target.DrawText(
                &s.encode_utf16().collect::<Vec<_>>(),
                &*f,
                &r,
                self.brush(rgb),
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
    }
    pub fn picture(&self, r: BoxF, pixels: &[u8], side: u32) -> Result<()> {
        if pixels.len() != side as usize * side as usize * 4 {
            return Err("A preview has the wrong size.".into());
        }
        unsafe {
            let bmp = self.target.CreateBitmap(
                D2D_SIZE_U {
                    width: side,
                    height: side,
                },
                Some(pixels.as_ptr().cast()),
                side * 4,
                &D2D1_BITMAP_PROPERTIES {
                    pixelFormat: FORMAT,
                    dpiX: 96.,
                    dpiY: 96.,
                },
            )?;
            self.target.DrawBitmap(
                &bmp,
                Some(&r),
                1.,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
        Ok(())
    }
}
