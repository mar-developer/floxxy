//! The offline demo owns one simulation. JavaScript reads a picture before
//! asking for the next step, just as the desktop apps do.
use floxxy_core::*;
use std::cell::RefCell;

thread_local! {
    static CHASE: RefCell<Sim> = RefCell::new(Sim::new(Config::default()));
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn launch(seed: u32) {
    CHASE.with_borrow_mut(|sim| {
        *sim = Sim::new(Config {
            seed: seed.into(),
            ..Config::default()
        })
    });
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn catalog_count() -> usize {
    Sim::catalog().len()
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn name(index: usize) -> *const u8 {
    Sim::catalog()[index].name.as_ptr()
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn name_len(index: usize) -> usize {
    Sim::catalog()[index].name.len()
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn quick_rest(quick: bool) {
    CHASE.with_borrow_mut(|sim| sim.set_quick_rest(quick));
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn choose_chicken(chicken: u16, size: usize) {
    CHASE.with_borrow_mut(|sim| {
        sim.set_chicken(ChickenId(chicken));
        sim.set_size([Size::Small, Size::Medium, Size::Large][size]);
    });
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn step(
    dt: f32,
    x: f32,
    y: f32,
    held: u8,
    pressed: u8,
    scroll: f32,
    w: f32,
    h: f32,
    density: f32,
) -> f32 {
    CHASE.with_borrow_mut(|sim| {
        let step = sim.step(&Input {
            dt,
            pointer: Point { x, y },
            held: Buttons(held),
            pressed: Buttons(pressed),
            scroll,
            screens: &[Screen {
                frame: Rect { x: 0., y: 0., w, h },
                units_per_point: 1.,
                pixels_per_unit: density,
            }],
        });
        while sim.take_cue().is_some() {}
        step.next_in
    })
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn count() -> usize {
    CHASE.with_borrow(Sim::picture_count)
}

macro_rules! field {
    ($name:ident,$ty:ty,$field:ident) => {
        #[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
        pub extern "C" fn $name(i: usize) -> $ty {
            CHASE.with_borrow(|sim| sim.picture(i).$field)
        }
    };
}
field!(left, f32, x);
field!(top, f32, y);
field!(side, u32, width_px);
field!(changed, bool, changed);
field!(id, u32, id);

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn pixels(i: usize) -> *const u8 {
    CHASE.with_borrow(|sim| sim.picture(i).pixels.as_ptr())
}

// Read just the motion state when timing the same module in Node.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn action() -> u8 {
    CHASE.with_borrow(|sim| sim.animations().next().unwrap().behaviour as u8)
}
