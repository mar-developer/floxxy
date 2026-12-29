use crate::interface::*;

pub struct Engine(floxxy_core::Sim);

impl Sim for Engine {
    fn new(config: Config) -> Self {
        Self(floxxy_core::Sim::new(config))
    }
    fn catalog() -> &'static [ChickenInfo] {
        floxxy_core::Sim::catalog()
    }
    fn chicken(&self) -> ChickenId {
        self.0.chicken()
    }
    fn set_chicken(&mut self, id: ChickenId) {
        self.0.set_chicken(id)
    }
    fn size(&self) -> Size {
        self.0.size()
    }
    fn set_size(&mut self, size: Size) {
        self.0.set_size(size)
    }
    fn paused(&self) -> bool {
        self.0.paused()
    }
    fn set_paused(&mut self, paused: bool) {
        self.0.set_paused(paused)
    }
    fn step(&mut self, input: &Input) -> Step {
        self.0.step(input)
    }
    fn picture_count(&self) -> usize {
        self.0.picture_count()
    }
    fn picture(&self, index: usize) -> Picture<'_> {
        self.0.picture(index)
    }
    fn take_cue(&mut self) -> Option<Cue> {
        self.0.take_cue()
    }
    fn preview(id: ChickenId, time: f32, box_px: u32, order: PixelOrder) -> Vec<u8> {
        floxxy_core::preview(id, time, box_px, order)
    }
}

impl Engine {
    pub fn drain_cues(&mut self, mut play: impl FnMut(Cue)) {
        while let Some(cue) = self.take_cue() {
            play(cue);
        }
    }
}

#[test]
fn daily_pecks_are_capped_before_the_player() {
    let mut engine = Engine::new(Config {
        seed: 1,
        pixel_order: PixelOrder::Bgra,
    });
    let screens = [crate::model::screen(0, 0, 1920, 1080, 96)];
    let mut pecks = Vec::new();
    for i in 0..1000 {
        // Small nudges during a normal rest must not restart the sound budget.
        engine.step(&Input {
            dt: 0.1,
            pointer: Point {
                x: 600. + (i / 40) as f32 * 3.2,
                y: 500.,
            },
            screens: &screens,
            ..Default::default()
        });
        engine.drain_cues(|cue| {
            if cue.sound == Sound::Peck {
                pecks.push(i);
            }
        });
        assert!(engine.take_cue().is_none());
    }
    println!("Peck cues delivered in 100 seconds, in tenths of a second: {pecks:?}");
    assert_eq!(pecks.len(), 5);
    assert!(pecks.windows(2).all(|pair| pair[0] < pair[1]));
}
