//! C entry points for the native app. See `core/include/floxxy_core.h`.
//! A null handle is harmless. Non-null handles must come from [floxxy_sim_new]
//! and remain live with exclusive access during mutable calls. Output pointers
//! must be writable and must not overlap any input or simulation storage.

use crate::sim::*;
use std::{
    ffi::c_char,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr, slice,
};

/// Creation settings. Unknown byte orders default to RGBA.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloxxyConfig {
    /// Seed for motion.
    pub seed: u64,
    /// Byte representation of [PixelOrder].
    pub pixel_order: u8,
}

/// C representation of [Input] with the screen slice split into two fields.
#[repr(C)]
pub struct FloxxyInput {
    /// Elapsed seconds.
    pub dt: f32,
    /// Current pointer position.
    pub pointer: Point,
    /// Buttons down.
    pub held: Buttons,
    /// Buttons pressed since the previous step.
    pub pressed: Buttons,
    /// Wheel movement.
    pub scroll: f32,
    /// Array of screen descriptions.
    pub screens: *const Screen,
    /// Number of elements in screens.
    pub screen_count: usize,
}

/// One picker entry. Both strings are NUL-terminated UTF-8.
#[repr(C)]
pub struct FloxxyChickenInfo {
    /// Saved selection.
    pub id: ChickenId,
    /// Given name.
    pub name: *const c_char,
    /// Breed name.
    pub breed: *const c_char,
    /// Body to pose.
    pub body: Body,
}

// SAFETY: sharing a record shares only immutable values and raw pointers.
// Dereferencing a pointer still requires unsafe. Catalog strings live forever.
unsafe impl Sync for FloxxyChickenInfo {}

/// A view of simulation-owned pixels. Invalidated by the next mutable call.
#[repr(C)]
pub struct FloxxyPicture {
    /// Window id.
    pub id: u32,
    /// Left.
    pub x: f32,
    /// Top.
    pub y: f32,
    /// Desktop width.
    pub w: f32,
    /// Desktop height.
    pub h: f32,
    /// Pixel width.
    pub width_px: u32,
    /// Pixel height.
    pub height_px: u32,
    /// Packed premultiplied rows.
    pub pixels: *const u8,
    /// Whether to copy new pixels.
    pub changed: bool,
}

fn guard<T: Default>(f: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_default()
}

fn order(value: u8) -> PixelOrder {
    if value == PixelOrder::Bgra as u8 {
        PixelOrder::Bgra
    } else {
        PixelOrder::Rgba
    }
}

/// Create an opaque handle or return null.
#[unsafe(no_mangle)]
pub extern "C" fn floxxy_sim_new(config: FloxxyConfig) -> *mut Sim {
    guard(|| {
        Box::into_raw(Box::new(Sim::new(Config {
            seed: config.seed,
            pixel_order: order(config.pixel_order),
        })))
    })
}

/// Release a handle.
/// # Safety
/// Pass null or an owned handle exactly once. Do not use its pixels afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_free(sim: *mut Sim) {
    guard(|| {
        if !sim.is_null() {
            drop(unsafe { Box::from_raw(sim) });
        }
    })
}

/// Borrow the catalog for the lifetime of the program.
/// # Safety
/// A non-null count must point to writable storage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_catalog(count: *mut usize) -> *const FloxxyChickenInfo {
    guard(|| {
        if !count.is_null() {
            unsafe { count.write(C_CHICKENS.len()) };
        }
        C_CHICKENS.as_ptr()
    })
}

/// Return the selection.
/// # Safety
/// Pass null or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_chicken(sim: *const Sim) -> ChickenId {
    guard(|| {
        unsafe { sim.as_ref() }
            .map(Sim::chicken)
            .unwrap_or_default()
    })
}

/// Change the selection.
/// # Safety
/// Pass null or an exclusive live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_set_chicken(sim: *mut Sim, id: ChickenId) {
    guard(|| {
        if let Some(sim) = unsafe { sim.as_mut() } {
            sim.set_chicken(id);
        }
    })
}

/// Return the display size.
/// # Safety
/// Pass null or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_size(sim: *const Sim) -> Size {
    guard(|| unsafe { sim.as_ref() }.map(Sim::size).unwrap_or_default())
}

/// Change the display size. Ignore invalid sizes.
/// # Safety
/// Pass null or an exclusive live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_set_size(sim: *mut Sim, size: u8) {
    guard(|| {
        if let Some(sim) = unsafe { sim.as_mut() }
            && let Some(&size) = [Size::Small, Size::Medium, Size::Large].get(size as usize)
        {
            sim.set_size(size);
        }
    })
}

/// Return whether paused.
/// # Safety
/// Pass null or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_paused(sim: *const Sim) -> bool {
    guard(|| unsafe { sim.as_ref() }.is_some_and(Sim::paused))
}

/// Pause or resume.
/// # Safety
/// Pass null or an exclusive live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_set_paused(sim: *mut Sim, paused: bool) {
    guard(|| {
        if let Some(sim) = unsafe { sim.as_mut() } {
            sim.set_paused(paused);
        }
    })
}

/// Choose short rest timings for a demo.
/// # Safety
/// Pass null or an exclusive live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_set_quick_rest(sim: *mut Sim, quick: bool) {
    guard(|| {
        if let Some(sim) = unsafe { sim.as_mut() } {
            sim.set_quick_rest(quick);
        }
    })
}

/// Consume one app sample.
/// # Safety
/// Pass null or an exclusive live handle. Non-null input and its screen array
/// must be aligned, readable and unchanged for the entire call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_step(sim: *mut Sim, input: *const FloxxyInput) -> Step {
    guard(|| {
        let (Some(sim), Some(i)) = (unsafe { sim.as_mut() }, unsafe { input.as_ref() }) else {
            return Step::default();
        };
        let screens = if i.screen_count == 0 {
            &[]
        } else if i.screens.is_null() || i.screen_count > isize::MAX as usize / size_of::<Screen>()
        {
            return Step::default();
        } else {
            unsafe { slice::from_raw_parts(i.screens, i.screen_count) }
        };
        sim.step(&Input {
            dt: i.dt,
            pointer: i.pointer,
            held: i.held,
            pressed: i.pressed,
            scroll: i.scroll,
            screens,
        })
    })
}

/// Count the current pictures.
/// # Safety
/// Pass null or a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_picture_count(sim: *const Sim) -> usize {
    guard(|| unsafe { sim.as_ref() }.map_or(0, Sim::picture_count))
}

/// Write the indexed picture on success.
/// # Safety
/// Pass null or a live handle and independent writable output storage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_picture(
    sim: *const Sim,
    index: usize,
    out: *mut FloxxyPicture,
) -> bool {
    guard(|| {
        let Some(sim) = (unsafe { sim.as_ref() }) else {
            return false;
        };
        if out.is_null() || index >= sim.picture_count() {
            return false;
        }
        let p = sim.picture(index);
        unsafe {
            out.write(FloxxyPicture {
                id: p.id,
                x: p.x,
                y: p.y,
                w: p.w,
                h: p.h,
                width_px: p.width_px,
                height_px: p.height_px,
                pixels: p.pixels.as_ptr(),
                changed: p.changed,
            });
        }
        true
    })
}

/// Write and remove the oldest cue on success.
/// # Safety
/// Pass null or an exclusive live handle and independent writable output storage.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_sim_take_cue(sim: *mut Sim, out: *mut Cue) -> bool {
    guard(|| {
        if out.is_null() {
            return false;
        }
        let Some(cue) = unsafe { sim.as_mut() }.and_then(Sim::take_cue) else {
            return false;
        };
        unsafe { out.write(cue) };
        true
    })
}

/// Draw a picker image into caller-owned storage.
/// # Safety
/// A non-null output must have capacity writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn floxxy_preview(
    id: ChickenId,
    time: f32,
    box_px: u32,
    pixel_order: u8,
    out: *mut u8,
    capacity: usize,
) -> bool {
    guard(|| {
        let side = box_px as usize;
        let Some(len) = side.checked_mul(side).and_then(|n| n.checked_mul(4)) else {
            return false;
        };
        if out.is_null() || len == 0 || len > capacity || len > isize::MAX as usize {
            return false;
        }
        let pixels = preview(id, time, box_px, order(pixel_order));
        if pixels.len() != len {
            return false;
        }
        unsafe {
            ptr::copy_nonoverlapping(pixels.as_ptr(), out, len);
        }
        true
    })
}
