/// Position in desktop units. Right and down are positive.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    /// Horizontal coordinate.
    pub x: f32,
    /// Vertical coordinate.
    pub y: f32,
}

/// Screen bounds in desktop units, including the top and left edges.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
}

/// One screen in the global desktop coordinate system.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    /// Screen bounds.
    pub frame: Rect,
    /// Desktop units to each point of chicken size.
    pub units_per_point: f32,
    /// Device pixels to each desktop unit.
    pub pixels_per_unit: f32,
}

/// Mouse button bits. Combine buttons by ORing their bits.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Buttons(pub u8);
impl Buttons {
    /// Left button bit.
    pub const LEFT: u8 = 1;
    /// Right button bit.
    pub const RIGHT: u8 = 2;
    /// Middle button bit.
    pub const MIDDLE: u8 = 4;
}

/// One sample from the app.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input<'a> {
    /// Elapsed seconds, clamped to 0 through 0.1.
    pub dt: f32,
    /// Current position of the pointer.
    pub pointer: Point,
    /// Buttons currently down.
    pub held: Buttons,
    /// Buttons pressed since the last step, even if released already.
    pub pressed: Buttons,
    /// Wheel movement in notches, positive away from the user.
    pub scroll: f32,
    /// All displays, or an empty slice for an unbounded desktop.
    pub screens: &'a [Screen],
}

/// Byte order within each premultiplied pixel.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PixelOrder {
    /// Red, green, blue, alpha.
    #[default]
    Rgba,
    /// Blue, green, red, alpha.
    Bgra,
}

/// Options fixed for a simulation's lifetime.
#[derive(Clone, Copy, Debug, Default)]
pub struct Config {
    /// Seed for deterministic variation.
    pub seed: u64,
    /// Format of every picture.
    pub pixel_order: PixelOrder,
}

/// Display size before screen scaling.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    /// Small chicken.
    Small,
    /// Default chicken size.
    #[default]
    Medium,
    /// Large chicken.
    Large,
}

pub use crate::chickens::Body;

/// Stable catalog index. Zero selects Ruby.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChickenId(pub u16);

/// A chicken available to the picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChickenInfo {
    /// Saved selection.
    pub id: ChickenId,
    /// Given name.
    pub name: &'static str,
    /// Breed name.
    pub breed: &'static str,
    /// Which rig to pose.
    pub body: Body,
}

/// One window's content, borrowed from the latest step.
#[derive(Debug, PartialEq)]
pub struct Picture<'a> {
    /// Stable for the lifetime of this chicken, egg or feather.
    pub id: u32,
    /// Left in desktop units.
    pub x: f32,
    /// Top in desktop units.
    pub y: f32,
    /// Width in desktop units.
    pub w: f32,
    /// Height in desktop units.
    pub h: f32,
    /// Width in device pixels.
    pub width_px: u32,
    /// Height in device pixels.
    pub height_px: u32,
    /// Packed premultiplied rows from top to bottom, in the configured order.
    pub pixels: &'a [u8],
    /// False if the app can reuse the last pixel block for this id.
    pub changed: bool,
}

/// Sound clip to play.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// Hen or rooster call.
    Cluck,
    /// Beak tapping the ground.
    Peck,
    /// Startled call.
    Squawk,
    /// Wing beat.
    Flap,
    /// Rooster waking.
    Crow,
    /// Chick call.
    Cheep,
    /// Settling down.
    Coo,
    /// Egg appearing.
    EggPop,
}

/// Playback request in simulation order.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// Clip selection.
    pub sound: Sound,
    /// Gain from zero to one, before the user's volume setting.
    pub gain: f32,
}

/// Scheduling hint after a step.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// Suggested seconds to wait. Step sooner on any input.
    pub next_in: f32,
}

impl Default for Step {
    fn default() -> Self {
        Self {
            next_in: super::tuning::SLEEP_STEP,
        }
    }
}

/// Motion to pose. Each variant defines the meaning of Animation::phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behaviour {
    /// Watching the pointer before the next peck.
    Watch,
    /// One walking stride.
    Walk,
    /// One running stride with wing beats.
    Run,
    /// One wing beat, including takeoff and descent.
    Fly,
    /// Feet touching down and absorbing the landing.
    Land,
    /// Gentle jab at a stationary pointer.
    Peck,
    /// Sharp jab at the saved click location.
    Click,
    /// Hop with wings spread.
    Startle,
    /// One sweep of a foot in the indicated direction.
    Scratch,
    /// Hanging on by the beak, looping while held.
    Drag,
    /// Looking from side to side.
    Look,
    /// Inspecting the ground and pecking for food.
    Forage,
    /// Lowering the body to rest.
    Settle,
    /// Head tucked, one breath.
    Sleep,
    /// Rooster stretching up to call.
    Crow,
    /// Chick pitching forward and recovering.
    Stumble,
}

/// Plain data for posing one chicken. Angles run clockwise from screen right.
/// The ground position stays under the feet even during a hop or flight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Animation {
    /// Window id, independent of the selected catalog entry.
    pub id: u32,
    /// Chicken to draw.
    pub chicken: ChickenId,
    /// Centre between the feet, in desktop units.
    pub position: Point,
    /// Body heading in radians.
    pub facing: f32,
    /// Distance above the ground in points.
    pub height: f32,
    /// Current motion.
    pub behaviour: Behaviour,
    /// Fraction from zero to one of this action or repeating cycle.
    pub phase: f32,
    /// Travel speed in points per second.
    pub speed: f32,
    /// Ground target for the beak in desktop units. Clicks keep their original target.
    pub aim: Point,
    /// Positive one for scrolling away, negative one towards, otherwise zero.
    pub scratch_direction: i8,
}
