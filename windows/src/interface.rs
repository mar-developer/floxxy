//! Windows side of the simulation contract.
pub use floxxy_core::{
    Buttons, ChickenId, ChickenInfo, Config, Cue, Input, Picture, PixelOrder, Point, Rect, Screen,
    Size, Sound, Step,
};

#[cfg_attr(not(windows), allow(dead_code))]
pub trait Sim: Sized {
    fn new(config: Config) -> Self;

    /// The chickens that can be picked, in a fixed order.
    fn catalog() -> &'static [ChickenInfo];

    fn chicken(&self) -> ChickenId;
    fn set_chicken(&mut self, id: ChickenId);
    fn size(&self) -> Size;
    fn set_size(&mut self, size: Size);

    /// While paused there are no pictures and no cues, and steps do nothing.
    fn set_paused(&mut self, paused: bool);
    fn paused(&self) -> bool;

    /// Advance the simulation.
    fn step(&mut self, input: &Input) -> Step;

    /// The pictures to show after the latest step. Usually one, the chicken.
    /// Short-lived things such as an egg or a falling feather are extra pictures.
    fn picture_count(&self) -> usize;
    fn picture(&self, index: usize) -> Picture<'_>;

    /// Sounds to play, oldest first. Returns None when there are no more.
    fn take_cue(&mut self) -> Option<Cue>;

    /// A chicken turning on the spot, for the picker. `time` is in seconds and
    /// loops. The image is `box_px` wide and high. Needs no Sim.
    fn preview(id: ChickenId, time: f32, box_px: u32, order: PixelOrder) -> Vec<u8>;
}
