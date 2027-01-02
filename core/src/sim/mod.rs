//! Deterministic pointer-driven motion and pictures for the desktop apps and page.
mod behaviour;
mod catalog;
mod desktop;
mod egg;
mod family;
mod gestures;
mod motion;
mod render;
mod tuning;
mod types;

use crate::maths::min;
use behaviour::{Bird, Hatchling, Spawn};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use catalog::C_CHICKENS;
use catalog::CHICKENS;
use desktop::Desktop;
use egg::Egg;
use gestures::Gestures;
use render::{BirdPicture, Cycle, Image, Stream, Subject, Trail};
use std::collections::VecDeque;
use tuning::*;
pub use types::*;

/// Self-contained flock, gesture history, pictures and pending sound cues.
/// The app supplies all time and input through [Sim::step].
pub struct Sim {
    config: Config,
    selection: ChickenId,
    size: Size,
    paused: bool,
    rest: Rest,
    gestures: Gestures,
    bird: Option<Bird>,
    egg: Option<Egg>,
    streams: [Stream; FLOCK],
    hatchlings: Vec<Hatchling>,
    formation: family::Formation,
    feathers: Vec<Feather>,
    images: Vec<Image>,
    cues: VecDeque<Cue>,
    next_id: u32,
}

impl Sim {
    /// Start with Ruby at medium size. The first step positions her.
    pub fn new(config: Config) -> Sim {
        let _ = Self::catalog();
        Sim {
            config,
            selection: ChickenId::default(),
            size: Size::Medium,
            paused: false,
            rest: DAILY,
            gestures: Gestures::default(),
            bird: None,
            egg: None,
            streams: [Stream::default(); FLOCK],
            hatchlings: Vec::with_capacity(MAX_HATCHLINGS),
            formation: family::Formation::default(),
            feathers: Vec::new(),
            images: Vec::new(),
            cues: VecDeque::new(),
            next_id: 1,
        }
    }

    /// All picker choices in stable order.
    pub fn catalog() -> &'static [ChickenInfo] {
        &CHICKENS
    }

    /// Current selection.
    pub fn chicken(&self) -> ChickenId {
        self.selection
    }

    /// Pick a chicken. Ignore unknown ids, including stale saved settings.
    pub fn set_chicken(&mut self, id: ChickenId) {
        if id != self.selection && CHICKENS.get(id.0 as usize).is_some() {
            self.selection = id;
            self.bird = None;
            self.hatchlings.clear();
            self.formation = family::Formation::default();
            self.egg = None;
            self.feathers.clear();
            self.images.clear();
            self.streams = [Stream::default(); FLOCK];
            self.cues.clear();
            self.gestures = Gestures::default();
        }
    }

    /// Current display size.
    pub fn size(&self) -> Size {
        self.size
    }

    /// Use this size from the next step.
    pub fn set_size(&mut self, size: Size) {
        self.size = size;
    }

    /// Hide the picked chicken, discard its egg and hatchlings and clear pending cues.
    pub fn set_paused(&mut self, paused: bool) {
        if paused {
            self.egg = None;
            self.hatchlings.clear();
            self.formation = family::Formation::default();
            self.cues.clear();
            if let Some(bird) = &mut self.bird {
                bird.forget_family();
            }
            self.images.clear();
            self.streams = [Stream::default(); FLOCK];
        }
        self.paused = paused;
    }

    /// Whether the flock is hidden.
    pub fn paused(&self) -> bool {
        self.paused
    }

    /// Use shorter idle timings for demonstrations. Daily timing is the default.
    pub fn set_quick_rest(&mut self, quick: bool) {
        self.rest = if quick { QUICK } else { DAILY };
    }

    /// Advance the flock, draw the new pictures and suggest the next step time.
    pub fn step(&mut self, input: &Input) -> Step {
        if self.paused {
            return Step {
                next_in: SLEEP_STEP,
            };
        }
        let desktop = Desktop(input.screens);
        let target = desktop.place(if input.pointer.valid() {
            input.pointer
        } else {
            self.gestures.last.unwrap_or_default()
        });
        let input = Input {
            dt: if input.dt.is_nan() {
                0.
            } else {
                input.dt.clamp(0., SLEEP_STEP)
            },
            pointer: target.position,
            scroll: if input.scroll.is_finite() {
                input.scroll
            } else {
                0.
            },
            ..*input
        };
        let events = self.gestures.sample(&input, target.units);
        // The size names refer to a hen. All three bodies share her scale.
        let height = |id| points(self.size) * catalog::rig(id).height();
        if self.bird.is_none() {
            let size = height(self.selection);
            let position = desktop.behind(input.pointer, Point::heading(0.), size);
            self.bird = Some(Bird::new(
                self.next_id,
                self.selection,
                self.config.seed,
                position,
                input.pointer,
            ));
            self.next_id = self.next_id.wrapping_add(1);
        }
        self.feathers.retain_mut(|feather| {
            feather.age += input.dt;
            feather.age < FEATHER_LIFE
        });
        let bird = self.bird.as_mut().unwrap();
        let size = height(bird.pose.chicken);
        bird.rest = self.rest;
        // Block another egg while a shell is present or the family is full.
        if self.hatchlings.len() == MAX_HATCHLINGS
            || self.egg.as_ref().is_some_and(|e| e.age >= f64::from(LAY))
        {
            bird.rest.egg = f32::INFINITY;
        }
        let spawn = bird.advance(&input, &events, size, &mut self.cues);
        let pose = bird.pose;
        let mut next_in = match pose.behaviour {
            Behaviour::Sleep => SLEEP_STEP,
            Behaviour::Watch if !events.active && !bird.waking() => WATCH_STEP,
            // Looking, foraging and settling move the head continuously.
            _ => ACTIVE_STEP,
        };
        let older = self.hatchlings.len();
        let mut hatchling_dt = input.dt;
        if let Some(egg) = &mut self.egg {
            let waiting = egg.age < egg.hatch;
            if waiting {
                egg.watch(
                    pose.position,
                    height(egg.hen) * desktop.place(egg.position()).units,
                );
            }
            egg.age += f64::from(input.dt);
            if waiting && egg.age >= egg.hatch {
                // Count only the part of this step after the shell opens.
                hatchling_dt = (egg.age - egg.hatch) as f32;
                let position = desktop.place(egg.position()).position;
                self.hatchlings.push(Hatchling::hatch(
                    self.next_id,
                    pose,
                    position,
                    self.config.seed,
                ));
                self.hatchlings[older].join(older);
                self.hatchlings[0].quiet();
                self.next_id = self.next_id.wrapping_add(1);
                if self.hatchlings.len() < MAX_HATCHLINGS {
                    bird.hatched(hatchling_dt);
                }
                play(&mut self.cues, Sound::Cheep, CALL_GAIN);
            }
            if egg.age >= egg.hatch + f64::from(SHELL_FADE) {
                self.egg = None;
            }
        }
        let waiting = self
            .egg
            .as_ref()
            .filter(|e| e.age < e.hatch)
            .map(Egg::resting_place);
        // Reserve space for the second egg as soon as the eldest can walk back to it.
        let goals = (self.hatchlings.len() > 1 || (older == 1 && waiting.is_some())).then(|| {
            self.formation
                .goals(pose, &input, points(self.size), &self.hatchlings, waiting)
        });
        for (i, hatchling) in self.hatchlings.iter_mut().enumerate() {
            hatchling.assigned = goals.map(|spots| spots[i]);
            let startled = matches!(spawn, Some(Spawn::Feathers(_)));
            let delay = hatchling.advance(
                pose,
                &Input {
                    dt: if i == older { hatchling_dt } else { input.dt },
                    ..input
                },
                size,
                height(hatchling.bird.pose.chicken),
                startled,
                &mut self.cues,
            );
            next_in = min(next_in, delay);
        }
        match spawn {
            Some(Spawn::Egg) => {
                self.egg = Some(Egg::lay(
                    self.next_id,
                    pose,
                    size,
                    &desktop,
                    self.rest.hatch,
                    (&self.hatchlings, &self.streams),
                    input.pointer,
                ));
                self.next_id = self.next_id.wrapping_add(1);
            }
            Some(Spawn::Feathers(n)) => {
                for i in 0..n {
                    self.feathers.push(Feather {
                        id: self.next_id,
                        origin: pose.position,
                        chicken: pose.chicken,
                        age: 0.,
                        side: if i == 0 { -1. } else { 1. },
                        size,
                        units: desktop.place(pose.position).units,
                    });
                    self.next_id = self.next_id.wrapping_add(1);
                }
            }
            None => {}
        }
        self.draw(&desktop, input.dt, next_in)
    }

    fn draw(&mut self, desktop: &Desktop, dt: f32, mut next_in: f32) -> Step {
        let bird = self.bird.as_mut().unwrap();
        let pose = bird.pose;
        let height = |id| points(self.size) * catalog::rig(id).height();
        self.images.retain(|image| {
            pose.id == image.id
                || self.hatchlings.iter().any(|c| c.bird.pose.id == image.id)
                || self.egg.as_ref().is_some_and(|egg| egg.id == image.id)
                || self.feathers.iter().any(|f| f.id == image.id)
        });
        let order = self.config.pixel_order;
        let main_id = pose.id;
        let main_x = pose.position.x;
        let egg = self
            .egg
            .as_ref()
            .filter(|e| !self.hatchlings.is_empty() && e.age < e.hatch)
            .map(|e| e.bounds(height(e.hen) * desktop.place(e.position()).units));
        let trails = if pose.behaviour == Behaviour::Sleep {
            let sleeper = |a: Animation| (desktop.place(a.position), height(a.chicken));
            let mut birds = [sleeper(pose); FLOCK];
            for (i, chick) in self.hatchlings.iter().enumerate() {
                birds[i + 1] = sleeper(chick.bird.pose);
            }
            Trail::family(
                desktop,
                &birds[..=self.hatchlings.len()],
                &mut self.streams,
                egg,
            )
        } else {
            self.streams = [Stream::default(); FLOCK];
            [None; FLOCK]
        };
        // No anticipation on later eggs: the first pair must look the
        // same until the instant the next egg actually appears.
        let laying = if self.hatchlings.is_empty() {
            bird.laying()
        } else {
            self.egg
                .as_ref()
                .map_or(0., |e| crate::maths::ease(1. - e.age as f32 / LAY))
        };
        let mut clock = None;
        let group = self.hatchlings.len() > 1 || egg.is_some();
        let mut draw = |index: usize, bird: &mut Bird, emerge: f32| {
            let pose = bird.pose;
            let place = desktop.place(pose.position);
            let size = height(pose.chicken);
            let mut local = bird.motion.pose(
                &pose,
                size,
                place.units,
                dt,
                if index == 0 { laying } else { 0. },
            );
            if bird.motion.blending() {
                next_in = min(next_in, ACTIVE_STEP);
            }
            let mut drawn = size;
            if emerge < 1. {
                drawn *= 0.46 + 0.54 * emerge;
                let arc = libm::sinf(std::f32::consts::PI * emerge);
                local.lift += 0.12 * arc;
                local.head.beak_open = arc;
                for wing in &mut local.wings {
                    wing.open = 0.8 * arc;
                }
            }
            // The hatchling alternates pecks with looking around.
            // The main bird alternates them with watching the pointer.
            let nested = group && index > 0 && bird.motion.sleep_tick.is_some();
            let shift = if group && bird.motion.sleep_tick.is_some() {
                Trail::side_room(desktop, place, size, index, pose.position.x < main_x)
            } else {
                0
            };
            let cycle = match pose.behaviour {
                Behaviour::Sleep => Some(Cycle::Sleep(local.heading, nested, shift)),
                Behaviour::Peck if pose.id != main_id => Some(Cycle::GroundPeck),
                Behaviour::Watch | Behaviour::Peck => Some(Cycle::Watch),
                // A one-off transition is not a sample of the loop.
                // Keep the hatchling's recurring transitions from pecks.
                Behaviour::Look | Behaviour::Forage
                    if pose.id == main_id && bird.motion.blending() =>
                {
                    None
                }
                Behaviour::Look => Some(Cycle::Scan),
                Behaviour::Forage => Some(Cycle::Forage),
                _ => None,
            };
            let tick = bird.motion.sleep_tick;
            if index == 0 {
                clock = tick;
            }
            let letters = if group && index > 0 {
                self.streams[index].stagger(
                    clock.unwrap_or(0),
                    index,
                    tick.filter(|_| clock.is_some()),
                    trails[index],
                )
            } else {
                self.streams[index].sample(tick, trails[index])
            };
            if letters.is_some() || trails[index].is_some() && bird.motion.sleep_tick.is_some() {
                next_in = min(next_in, 1. / LETTER_HZ);
            }
            image_for(&mut self.images, pose.id).bird(
                place,
                pose.chicken,
                BirdPicture {
                    pose: local,
                    letters,
                    nested,
                    shift,
                },
                drawn,
                order,
                cycle,
            );
        };
        draw(0, bird, 1.);
        for (i, hatchling) in self.hatchlings.iter_mut().enumerate() {
            let emerge = hatchling.emerge();
            draw(i + 1, &mut hatchling.bird, emerge);
        }
        if let Some(egg) = &self.egg {
            let (shell, delay) = egg.frame();
            let place = desktop.place(egg.position());
            image_for(&mut self.images, egg.id).update(
                place,
                Subject::Egg(egg.hen, height(egg.hen), shell),
                order,
            );
            next_in = min(next_in, delay);
        }
        for feather in &self.feathers {
            let (position, subject) = feather.frame();
            image_for(&mut self.images, feather.id).update(desktop.place(position), subject, order);
            next_in = min(next_in, ACTIVE_STEP);
        }
        // Depth follows feet, never the top of a changing picture. Feathers
        // float over the flock. Equal depths retain their previous order.
        if self.egg.is_some() || !self.hatchlings.is_empty() {
            let depth = |id| {
                if id == pose.id {
                    return pose.position.y;
                }
                if let Some(hatchling) = self.hatchlings.iter().find(|h| h.bird.pose.id == id) {
                    return hatchling.bird.pose.position.y;
                }
                if let Some(egg) = &self.egg
                    && egg.id == id
                {
                    return desktop.place(egg.position()).position.y;
                }
                f32::INFINITY
            };
            // A band of nearly level feet has no total ordering. Insert
            // each picture only as far back as the clear crossings take it.
            let band = 2. * desktop.place(pose.position).units;
            for i in 1..self.images.len() {
                let y = depth(self.images[i].id);
                let mut j = i;
                while j > 0 {
                    let previous = depth(self.images[j - 1].id);
                    let crossed = if group {
                        previous > y + band
                    } else {
                        previous.total_cmp(&y).is_gt()
                    };
                    if !crossed {
                        break;
                    }
                    self.images.swap(j - 1, j);
                    j -= 1;
                }
            }
        }
        // A broken display scale produces no window. Resume with a fresh
        // picture as soon as the app supplies a usable screen again.
        self.images
            .retain(|image| !image.picture().pixels.is_empty());
        Step { next_in }
    }

    /// Pose inputs for every chicken, in flock order. Empty before the first step.
    pub fn animations(&self) -> impl ExactSizeIterator<Item = &Animation> {
        let count = usize::from(self.bird.is_some()) + self.hatchlings.len();
        (0..count).map(|i| {
            if i == 0 {
                &self.bird.as_ref().unwrap().pose
            } else {
                &self.hatchlings[i - 1].bird.pose
            }
        })
    }

    /// Pictures in back-to-front order, including the egg, hatchlings and feathers.
    pub fn picture_count(&self) -> usize {
        self.images.len()
    }

    /// Borrow a picture by list index. The index must be below [Sim::picture_count].
    pub fn picture(&self, index: usize) -> Picture<'_> {
        self.images[index].picture()
    }

    /// Remove the oldest cue, or return None if the queue is empty.
    pub fn take_cue(&mut self) -> Option<Cue> {
        self.cues.pop_front()
    }
}

fn image_for(images: &mut Vec<Image>, id: u32) -> &mut Image {
    if let Some(i) = images.iter().position(|image| image.id == id) {
        return &mut images[i];
    }
    images.push(Image::new(id));
    images.last_mut().unwrap()
}

fn play(cues: &mut VecDeque<Cue>, sound: Sound, gain: f32) {
    if cues.len() == MAX_CUES {
        cues.pop_front();
    }
    cues.push_back(Cue { sound, gain });
}

struct Feather {
    id: u32,
    origin: Point,
    chicken: ChickenId,
    age: f32,
    side: f32,
    size: f32,
    units: f32,
}

impl Feather {
    fn frame(&self) -> (Point, Subject) {
        let t = self.age / FEATHER_LIFE;
        let across = (t + SWAY * libm::sinf(3. * std::f32::consts::PI * t)) * FEATHER_DRIFT;
        let offset = Point {
            x: self.side * (across + self.size * 0.46),
            y: (t * t - FEATHER_HEIGHT - 0.18 * libm::sinf(2. * std::f32::consts::PI * t))
                * self.size,
        };
        (
            self.origin.offset(offset, self.units),
            Subject::Feather(self.chicken, self.size, 1. - t),
        )
    }
}

/// A looping turn for the picker, in a square of packed premultiplied pixels.
/// Time is in seconds. An unknown id falls back to Ruby.
pub fn preview(id: ChickenId, time: f32, box_px: u32, order: PixelOrder) -> Vec<u8> {
    let chicken = CHICKENS.get(id.0 as usize).unwrap_or(&CHICKENS[0]).id;
    let phase = if time.is_finite() {
        (time % PREVIEW_TURN) / PREVIEW_TURN
    } else {
        0.
    };
    render::preview(chicken, phase, box_px, order)
}
