# The interface between the core and the apps

This is the contract. The core implements it; the Mac app, the Windows app and the page are written against it. It exists so those parts can be built at the same time. Change it only through the lead, because every part depends on it.

Read `docs/ARCHITECTURE.md` first. Words such as pointer, chicken, body and breed are defined in `GLOSSARY.md`.

## Desktop units

All positions passed to and from the core are in **desktop units**: the system's own global desktop coordinates, with the origin at the top left of the main screen and y pointing down.

- On Mac a desktop unit is a point. The app flips AppKit's bottom-left origin before calling the core.
- On Windows a desktop unit is a physical pixel of the virtual desktop. The app is per-monitor DPI aware.

Each screen says how its units relate to size and to pixels:

| Field | Meaning | Mac | Windows |
| --- | --- | --- | --- |
| `units_per_point` | desktop units in one point (1/72 inch at normal scaling) | 1.0 | DPI / 96 |
| `pixels_per_unit` | device pixels in one desktop unit | the screen's backing scale factor | 1.0 |

The core sizes a chicken in points, so it looks the same size on every screen, and draws it at the pixel density of the screen it stands on.

## Types

Rust names. The C interface mirrors them field for field.

```rust
pub struct Point { pub x: f32, pub y: f32 }
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

pub struct Screen {
    pub frame: Rect,            // desktop units
    pub units_per_point: f32,
    pub pixels_per_unit: f32,
}

/// Bit set of mouse buttons: LEFT = 1, RIGHT = 2, MIDDLE = 4.
pub struct Buttons(pub u8);

pub struct Input<'a> {
    /// Seconds since the previous step. The core clamps it to 0.0..=0.1.
    pub dt: f32,
    /// Where the pointer is now.
    pub pointer: Point,
    /// Buttons held down right now.
    pub held: Buttons,
    /// Buttons that went down since the previous step, even if already released.
    pub pressed: Buttons,
    /// Wheel movement since the previous step, in notches. Positive is away
    /// from the user (scrolling up). Smooth trackpad scrolling gives fractions.
    pub scroll: f32,
    /// Every screen. May be empty, in which case the core does not keep the
    /// chicken inside any bounds.
    pub screens: &'a [Screen],
}

pub enum PixelOrder { Rgba, Bgra }

pub struct Config {
    /// Seed for the core's own random numbers.
    pub seed: u64,
    /// Byte order of every picture the core hands out. Both apps use Bgra;
    /// Rgba is the default.
    pub pixel_order: PixelOrder,
}

pub enum Size { Small, Medium, Large }
pub enum Body { Chick, Hen, Rooster }

/// Index into the catalog. Stable across runs, so apps may save it.
pub struct ChickenId(pub u16);

pub struct ChickenInfo {
    pub id: ChickenId,
    pub name: &'static str,   // "Ruby"
    pub breed: &'static str,  // "Rhode Island Red"
    pub body: Body,
}

/// One small image and where it belongs on the desktop.
pub struct Picture<'a> {
    /// Stable for as long as the thing it shows exists. The app keeps one
    /// window per id and removes windows whose id is no longer listed.
    pub id: u32,
    /// Top left corner and size, in desktop units.
    pub x: f32, pub y: f32, pub w: f32, pub h: f32,
    /// Size of the pixel block. Usually one pixel per device pixel, but at
    /// very high scaling the block can be smaller than the window, so the
    /// app always stretches it to `w` x `h`.
    pub width_px: u32, pub height_px: u32,
    /// width_px * height_px * 4 bytes, rows top to bottom, no padding,
    /// colour premultiplied by alpha, in the configured byte order.
    pub pixels: &'a [u8],
    /// False when the pixels are the same as the last time this id was
    /// listed, so the app only needs to move the window.
    pub changed: bool,
}

pub enum Sound { Cluck, Peck, Squawk, Flap, Crow, Cheep, Coo, EggPop }

pub struct Cue {
    pub sound: Sound,
    /// 0.0..=1.0, before the user's volume setting.
    pub gain: f32,
}

pub struct Step {
    /// How long the core would like to wait before the next step, in seconds.
    /// Small while the chicken moves, larger while it rests, and never more
    /// than 0.1, the longest `dt` the core accepts, counted from the moment
    /// `step` was called. The app may always step sooner. When the pointer
    /// moves, a button goes down or the wheel turns, it steps on its next
    /// screen refresh, and never more than once per refresh.
    pub next_in: f32,
}
```

## The simulation

```rust
impl Sim {
    pub fn new(config: Config) -> Sim;

    /// The chickens that can be picked, in a fixed order.
    pub fn catalog() -> &'static [ChickenInfo];

    pub fn chicken(&self) -> ChickenId;
    pub fn set_chicken(&mut self, id: ChickenId);
    pub fn size(&self) -> Size;
    pub fn set_size(&mut self, size: Size);

    /// While paused there are no pictures and no cues, and steps do nothing.
    pub fn set_paused(&mut self, paused: bool);
    pub fn paused(&self) -> bool;

    /// For demos only: run the rest sequence (look, forage, settle, sleep,
    /// egg) on short timings so all of it can be seen in a minute. Off by
    /// default. The desktop apps never turn it on.
    pub fn set_quick_rest(&mut self, quick: bool);

    /// Advance the simulation.
    pub fn step(&mut self, input: &Input) -> Step;

    /// The pictures to show after the latest step. Usually one, the chicken.
    /// An egg, up to three hatchlings and falling feathers are extra pictures,
    /// each with its own stable id; the shell pieces keep the egg's id until
    /// they fade.
    /// Pictures are listed back to front.
    pub fn picture_count(&self) -> usize;
    pub fn picture(&self, index: usize) -> Picture<'_>;

    /// Sounds to play, oldest first. Returns None when there are no more.
    pub fn take_cue(&mut self) -> Option<Cue>;
}

/// A chicken turning on the spot, for the picker. `time` is in seconds and
/// loops. The image is `box_px` wide and high. Needs no Sim.
pub fn preview(id: ChickenId, time: f32, box_px: u32, order: PixelOrder) -> Vec<u8>;
```

## Rules both sides rely on

- The first step puts the chicken near the pointer.
- The app picks `Config::seed`. In normal use it takes a new seed at each launch (the clock will do), so the chicken's small surprises are not the same every time. Tests use a fixed seed.
- The core never needs to be stepped at a fixed rate. It only uses `dt`.
- The app passes the real time since the previous step as `dt` and steps once. Because `next_in` is never more than the longest `dt` the core accepts, an app that steps when asked has all of its time counted. After a longer gap (the computer slept, the app stalled) the extra time is dropped on purpose; the app does not make it up with extra steps.
- A fast mouse can report movement many hundreds of times a second. The app gathers that input and steps at most once per screen refresh.
- A picture's place can fall between pixels. The app rounds it to whole pixels of the screen it is on.
- A click is taken from `pressed`, so a click shorter than one step is still seen. The app collects button-down events between steps.
- A drag is a button in `held` while the pointer moves; the core works that out itself.
- Muting and volume are the app's business. The core always produces cues; the app scales or drops them.
- Hiding the chicken with the hotkey is `set_paused(true)`.
- Saving settings is the app's business. It stores the chicken id, the size and its own settings, and sets them on a new `Sim` at start.
- The core never blocks, allocates large memory or does anything slow in `step`. One step and drawing one picture must fit easily inside one screen refresh.

## What the app does with a picture

1. Find or make the window for `picture.id`. The window is borderless, see-through, above normal windows, never takes focus and lets every mouse event through to what is underneath.
2. If `changed`, copy the pixels into the window.
3. Move the window so its top left is at `(x, y)` and its size is `(w, h)` desktop units. Stretch the pixel block to fill that size. At very high scaling the block can be smaller than the window, so never work out the window's size from `width_px` and `height_px`.
4. Stack the windows in the order the pictures were listed, back to front, after each step, even when no pixels changed.
5. Remove windows whose id was not listed this step.

## C interface for the Mac app

The core also builds as a static library with a C header at `core/include/floxxy_core.h`. Function names start with `floxxy_`, types with `Floxxy`. The simulation is an opaque pointer made by `floxxy_sim_new` and released by `floxxy_sim_free`. Every Rust method above has one C function with the same name and meaning, for example `floxxy_sim_step(sim, &input)` and `floxxy_sim_picture(sim, index, &out_picture)`. Pixel pointers stay valid until the next call that takes the simulation mutably. Catalog names are UTF-8, NUL-terminated and live for the whole run. No function may unwind into C; an internal failure returns a harmless default.

## Until the real parts land

The rig, the behaviours and the apps are being built at the same time. Until the real core is merged, each app is written against this document with its own stand-in that follows it exactly (a moving blob is enough). Swapping the stand-in for the real core must not need changes anywhere else in the app.
