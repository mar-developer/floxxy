use super::{
    Animation, Behaviour, Behaviour::*, Body, ChickenId, Cue, Input, Point, Sound,
    catalog::CHICKENS, desktop::Desktop, gestures::Events, tuning::*,
};
use crate::maths::{max, min};
use std::{
    collections::VecDeque,
    f32::consts::{PI, TAU},
};

mod hatchling;
pub(super) use hatchling::Hatchling;

/// Objects requested on entry to a behaviour.
pub(super) enum Spawn {
    Egg,
    Feathers(u32),
}

enum Request {
    Click(Point),
    Scratch(i8),
    Startle,
}

pub(super) struct Bird {
    pub pose: Animation,
    // Travel continues across gaps between screens. Only the projected
    // ground position in pose is ever exposed to the renderer.
    route: Point,
    pub motion: super::motion::Motion,
    stride: f32,
    pending: Option<Request>,
    age: f32,
    quiet: f32,
    pub rest: Rest,
    stand_up: f32,
    peck_spot: Point,
    spot_age: f32,
    audible: u8,
    air_speed: f32,
    stumble_in: f32,
    laid: bool,
    again_in: Option<f64>,
    random: u64,
    taps: ForageTaps,
}

// Independent states keep choosing a tap from changing stumbles or feathers.
fn next_random(state: &mut u64) -> u32 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*state >> 32) as u32
}

struct ForageTaps {
    random: u64,
    remaining: u32,
    last_gap: Option<usize>,
    down: bool,
}

impl ForageTaps {
    fn new(random: u64) -> Self {
        Self {
            random,
            remaining: 0,
            last_gap: None,
            down: false,
        }
    }

    fn contact(&mut self, first: bool, down: bool) -> bool {
        if first {
            self.remaining = 1 + next_random(&mut self.random) % FIRST_TAP_BY;
            self.last_gap = None;
            self.down = false;
        }
        if !down || self.down {
            self.down = down;
            return false;
        }
        self.down = true;
        self.remaining -= 1;
        if self.remaining > 0 {
            return false;
        }
        let choices = TAP_GAPS.len() - usize::from(self.last_gap.is_some());
        let mut index = next_random(&mut self.random) as usize % choices;
        if self.last_gap.is_some_and(|last| index >= last) {
            index += 1;
        }
        self.remaining = TAP_GAPS[index];
        self.last_gap = Some(index);
        true
    }
}

impl Bird {
    pub fn new(id: u32, chicken: ChickenId, seed: u64, position: Point, target: Point) -> Self {
        let delta = target.minus(position);
        let mut bird = Self {
            pose: Animation {
                id,
                chicken,
                position,
                facing: libm::atan2f(delta.y, delta.x),
                height: 0.,
                behaviour: Watch,
                phase: 0.,
                speed: 0.,
                aim: target,
                scratch_direction: 0,
            },
            route: position,
            motion: Default::default(),
            stride: 0.,
            pending: None,
            age: 0.,
            quiet: 0.,
            rest: DAILY,
            stand_up: 0.,
            peck_spot: target,
            spot_age: 0.,
            audible: 0,
            air_speed: 0.,
            stumble_in: 0.,
            laid: false,
            again_in: None,
            taps: ForageTaps::new(seed ^ u64::from(id)),
            random: seed ^ u64::from(id).wrapping_mul(0x9e3779b97f4a7c15),
        };
        bird.reset_stumble();
        bird
    }

    fn random(&mut self) -> u32 {
        next_random(&mut self.random)
    }

    fn reset_stumble(&mut self) {
        self.stumble_in = STUMBLE_MIN + STUMBLE_SPREAD * (self.random() as f32 / u32::MAX as f32);
    }

    pub fn waking(&self) -> bool {
        self.stand_up > 0.
    }

    pub fn forget_family(&mut self) {
        self.again_in = None;
    }

    pub fn hatched(&mut self, elapsed: f32) {
        // A wake while the egg waited already started a new rest.
        if self.laid {
            self.again_in = Some(f64::from(self.rest.again) - f64::from(elapsed));
        }
    }

    pub fn laying(&self) -> f32 {
        if CHICKENS[self.pose.chicken.0 as usize].body == Body::Hen {
            crate::maths::ease(1. - (self.quiet - self.rest.egg).abs() / LAY)
        } else {
            0.
        }
    }

    pub fn advance(
        &mut self,
        input: &Input,
        events: &Events,
        size: f32,
        cues: &mut VecDeque<Cue>,
    ) -> Option<Spawn> {
        let desktop = Desktop(input.screens);
        let body = CHICKENS[self.pose.chicken.0 as usize].body;
        let dt = input.dt;
        let old = self.pose.behaviour;
        let mut spawn = None;
        let mut play = |sound, gain| super::play(cues, sound, gain);
        let call = if body == Body::Chick {
            Sound::Cheep
        } else {
            Sound::Cluck
        };
        self.age += dt;
        if old == Sleep && events.active && body != Body::Rooster && !events.startled {
            self.stand_up = WAKE;
        }
        self.stand_up = max(self.stand_up - dt, 0.);
        if events.active || matches!(old, Walk | Run | Fly | Land | Stumble) {
            self.quiet = 0.;
            self.laid = false;
            self.again_in = None;
        } else {
            self.quiet += dt;
            if let Some(remaining) = &mut self.again_in {
                *remaining -= f64::from(dt);
            }
        }

        // A short click survives the chase. A real drag supersedes that click.
        // Flight, a startled hop and a wake-up call finish before ground input.
        if events.startled {
            self.pending = Some(Request::Startle);
        } else if !matches!(self.pending, Some(Request::Startle)) {
            if events.dragging {
                self.pending = None;
            } else if input.pressed.0 != 0 {
                self.pending = Some(Request::Click(input.pointer));
            } else if input.scroll != 0. {
                self.pending = Some(Request::Scratch(input.scroll.signum() as i8));
            }
        }
        let target = match self.pending {
            Some(Request::Click(point)) => point,
            _ => input.pointer,
        };
        let units = desktop.place(self.pose.position).units;
        let delta = target.minus(self.route);
        let direction = delta.direction(self.pose.facing);
        let goal = desktop.behind(target, direction, size);
        let distance = delta.length();
        let remaining = goal.minus(self.route).length();
        let range = distance / units;
        let turn = wrap(libm::atan2f(direction.y, direction.x) - self.pose.facing).abs();
        let reach = if old == Drag {
            max(GRAB, FLY_SPEED * dt)
        } else {
            GRAB
        };
        // A subpixel stop on the wrong side can put the pointer a whole
        // neck length beyond reach. Complete the crossing before contact.
        let crossing = desktop.place(goal).units != units;
        let close = remaining <= reach * units && turn < 0.6 && !crossing;
        let chasing = matches!(old, Walk | Run);
        let moving = crossing
            || remaining
                > units
                    * if chasing || self.quiet >= WATCH {
                        STOP
                    } else {
                        WALK
                    }
            || (chasing && self.age < MIN_GAIT)
            || (!close && (events.dragging || self.pending.is_some()));
        // Only a new stop or a real click replenishes the gentle pecks.
        // Slow drift across the same spot should not keep making noise.
        self.spot_age += dt;
        if input.pointer.minus(self.peck_spot).length() >= NEW_SPOT * units || input.pressed.0 != 0
        {
            self.peck_spot = input.pointer;
            self.audible = 0;
            self.spot_age = 0.;
        } else if self.spot_age >= 1. {
            self.peck_spot = input.pointer;
            self.spot_age = 0.;
        }
        let state = if self.waking() {
            Watch
        } else if old == Fly
            && !(self.pose.height == 0. && matches!(self.pending, Some(Request::Startle)))
        {
            Fly
        } else if old == Startle && self.age < STARTLE {
            Startle
        } else if matches!(self.pending, Some(Request::Startle)) {
            self.pending = None;
            self.motion.restart = old == Startle;
            spawn = Some(Spawn::Feathers(1 + self.random() % 2));
            self.age = 0.;
            Startle
        } else if (old == Sleep && events.active && body == Body::Rooster)
            || (old == Crow && self.age < CROW)
        {
            Crow
        } else if close && events.dragging {
            Drag
        } else if close && let Some(request) = self.pending.take() {
            match request {
                Request::Click(point) => {
                    self.motion.restart = old == Click;
                    self.pose.aim = point;
                    self.age = 0.;
                    play(Sound::Peck, CLICK_GAIN);
                    Click
                }
                Request::Scratch(sign) => {
                    if self.pose.scratch_direction != sign || self.age >= SCRATCH {
                        self.motion.restart = old == Scratch;
                        self.age = 0.;
                    }
                    self.pose.scratch_direction = sign;
                    Scratch
                }
                Request::Startle => unreachable!(),
            }
        } else if old == Click && self.age < CLICK && !events.dragging && self.pending.is_none() {
            Click
        } else if old == Scratch && self.age < SCRATCH && !events.dragging && self.pending.is_none()
        {
            Scratch
        } else if old == Stumble && self.age < STUMBLE {
            Stumble
        } else if old == Land && self.age < LAND && !moving {
            Land
        } else if moving {
            let short = body == Body::Chick
                || size < MEDIUM * super::catalog::rig(self.pose.chicken).height();
            if range >= if short { SHORT_FLIGHT } else { FLY } {
                Fly
            } else if (old == Run && (range > SLOW || self.age < MIN_GAIT))
                || (range >= RUN && (old != Walk || self.age >= MIN_GAIT || range > RUN * 1.5))
            {
                self.run(body, dt)
            } else {
                Walk
            }
        } else if self.quiet >= self.rest.sleep {
            Sleep
        } else if self.quiet >= self.rest.settle {
            Settle
        } else if self.quiet >= self.rest.forage {
            Forage
        } else if self.quiet >= self.rest.look {
            Look
        } else if (old == Watch && self.age >= WATCH && !events.active)
            || (old == Peck && self.age < PECK && !events.active)
        {
            Peck
        } else {
            Watch
        };

        if state != old || (state == Watch && events.active) {
            self.age = 0.;
        }
        if state != old {
            if old == Sleep && events.active {
                play(if state == Crow { Sound::Crow } else { call }, WAKE_GAIN);
            }
            match state {
                Fly => play(Sound::Flap, FLIGHT_GAIN),
                Peck if self.audible < AUDIBLE_PECKS => {
                    self.audible += 1;
                    play(Sound::Peck, PECK_GAIN);
                }
                Look | Stumble => play(call, CALL_GAIN),
                Settle => play(Sound::Coo, COO_GAIN),
                _ => {}
            }
        }
        if matches!(spawn, Some(Spawn::Feathers(_))) {
            play(Sound::Squawk, SQUAWK_GAIN);
            play(Sound::Flap, STARTLE_FLAP_GAIN);
        }
        let repeat = self.again_in.is_some_and(|remaining| remaining <= 0.);
        if body == Body::Hen
            && state == Sleep
            && (repeat || self.quiet >= self.rest.egg && !self.laid)
        {
            self.again_in = None;
            play(Sound::EggPop, EGG_GAIN);
            spawn = Some(Spawn::Egg);
            self.laid = true;
        }

        let target = if state == Click {
            self.pose.aim
        } else {
            target
        };
        if matches!(state, Walk | Run | Fly | Land | Stumble) {
            self.quiet = 0.;
        }
        self.travel(
            &Input {
                pointer: target,
                ..*input
            },
            state,
            size,
            goal,
            (range - 65.) * 4.8,
            events.pointer_moving && !matches!(self.pending, Some(Request::Click(_))),
        );
        // Only the main bird takes this path. The hatchling potters silently.
        if state == Forage
            && self.taps.contact(
                old != Forage,
                self.motion.forage_grounded(self.pose.phase, dt),
            )
        {
            play(Sound::Peck, FORAGE_GAIN);
        }
        spawn
    }

    fn run(&mut self, body: Body, dt: f32) -> Behaviour {
        if body == Body::Chick {
            self.stumble_in -= dt;
        }
        if self.stumble_in <= 0. {
            self.reset_stumble();
            Stumble
        } else {
            Run
        }
    }

    fn travel(
        &mut self,
        input: &Input,
        mut state: Behaviour,
        size: f32,
        goal: Point,
        run_speed: f32,
        moving_target: bool,
    ) {
        let desktop = Desktop(input.screens);
        let place = desktop.place(self.pose.position);
        let units = place.units;
        let dt = input.dt;
        let target = input.pointer;
        let delta = target.minus(self.route);
        let goal = if state == Click {
            desktop.behind(target, delta.direction(self.pose.facing), size)
        } else {
            goal
        };
        let waypoint = desktop.waypoint(self.route, goal);
        let path = waypoint.minus(self.route);
        let distance = path.length();
        let remaining = distance + goal.minus(waypoint).length();
        let direction = path.direction(self.pose.facing);
        // An intermediate crossing may lead away from the pointer.
        // Use the same heading for speed and steering until the final leg.
        let backwards = waypoint == goal && path.x * delta.x + path.y * delta.y < 0.;
        let facing = if waypoint == goal {
            delta.direction(self.pose.facing)
        } else {
            direction
        };
        let rig = super::catalog::rig(self.pose.chicken);
        let stride = super::motion::stride(rig, state == Run)
            * rig.view_for_height(size, 1.).points_per_unit;
        let cadence = if rig.chicken().body == Body::Chick || size < MEDIUM * rig.height() {
            QUICK_CADENCE
        } else {
            MAX_CADENCE
        };
        let limit = cadence * stride / super::motion::ground(direction).length();
        let turn = wrap(libm::atan2f(facing.y, facing.x) - self.pose.facing).abs();
        let aligned = crate::maths::ease((1.55 - turn) / 0.9);
        // Match a steady pointer's pace instead of sprinting to the inner
        // threshold, stopping, then changing gait on the very next step.
        let speed = match state {
            Walk => min(limit, min(WALK_SPEED, remaining / units * 9. + 6.)) * aligned,
            Run => min(limit, run_speed.clamp(80., RUN_SPEED)) * aligned,
            Fly => {
                let accel = FLY_SPEED / ACCELERATE;
                // Braking to zero against a moving target can leave us
                // matching its speed just outside the landing zone.
                let limit = if moving_target {
                    FLY_SPEED
                } else {
                    min(FLY_SPEED, libm::sqrtf(2. * accel * remaining / units))
                };
                self.air_speed = min(limit, self.air_speed + accel * dt) * aligned;
                self.air_speed
            }
            Drag | Click => FLY_SPEED,
            _ => 0.,
        };
        if state != Fly {
            self.air_speed = 0.;
        }
        let mut position = place.position;
        let mut left = max(remaining, 0.);
        if speed > 0. || state == Fly {
            let step = min(distance, speed * dt * units);
            self.route = if step >= distance {
                waypoint
            } else {
                self.route.offset(direction, step)
            };
            position = desktop.place(self.route).position;
            left = max(remaining - step, 0.);
            if state == Fly {
                // Descend one braking distance earlier and let the feet take
                // over when the remaining gap fits a short run. A parked
                // target still gets the full approach to the pecking spot.
                let touchdown = if matches!(self.pending, Some(Request::Startle)) {
                    // Finish coming down even if the shake reverses again.
                    left = 0.;
                    true
                } else if moving_target {
                    let near = left <= RUN_IN * units;
                    left = max(0., left - BRAKING_DISTANCE * units);
                    near
                } else {
                    left <= 0.
                };
                if touchdown && self.pose.height <= size * ALTITUDE * dt / LIFT {
                    state = Land;
                    self.age = 0.;
                }
            }
        } else if !matches!(state, Walk | Run) {
            self.route = position;
        }
        let pose = &mut self.pose;
        let travel = position.minus(pose.position);
        pose.speed = if dt > 0. {
            min(travel.length() / (dt * units), f32::MAX)
        } else {
            0.
        };
        if matches!(state, Walk | Run) {
            let distance = super::motion::ground(travel).length();
            let sign = if backwards { -1. } else { 1. };
            self.stride = (self.stride + sign * min(distance / (stride * units), cadence * dt))
                .rem_euclid(1.);
        }
        pose.position = position;
        pose.behaviour = state;
        if state != Scratch {
            pose.scratch_direction = 0;
        }
        let aim = if matches!(state, Walk | Run | Fly) && waypoint != goal {
            waypoint
        } else {
            input.pointer
        };
        self.animate(
            &Input {
                pointer: aim,
                ..*input
            },
            size,
            units,
            left,
        );
    }

    fn animate(&mut self, input: &Input, size: f32, units: f32, remaining: f32) {
        let pose = &mut self.pose;
        let state = pose.behaviour;
        let dt = input.dt;
        let duration = match state {
            Watch => WATCH,
            Walk | Run => 1.,
            Fly => FLY_CYCLE,
            Land => LAND,
            Peck => PECK,
            Click => CLICK,
            Startle => STARTLE,
            Scratch => SCRATCH,
            Drag => TUG,
            Look => LOOK_CYCLE,
            Forage => FORAGE_CYCLE,
            Settle => self.rest.sleep - self.rest.settle,
            Sleep => BREATH,
            Crow => CROW,
            Stumble => STUMBLE,
        };
        if matches!(state, Fly | Drag | Look | Forage | Sleep) {
            self.age %= duration;
        }
        pose.phase = if matches!(state, Walk | Run) {
            self.stride
        } else {
            min(self.age / duration, 1.)
        };
        pose.height = size
            * match state {
                Fly => {
                    let target = min(1., remaining / (units * DESCENT));
                    let old = pose.height / (size * ALTITUDE);
                    ALTITUDE * (old + (target - old).clamp(-dt / LIFT, dt / LIFT))
                }
                Startle => HOP * max(libm::sinf(pose.phase * PI), 0.),
                _ => 0.,
            };
        if state != Click {
            pose.aim = input.pointer;
        }
        let to = pose.aim.minus(pose.position);
        let angle = libm::atan2f(to.y, to.x);
        let turn = wrap(angle - pose.facing).clamp(-TURN_SPEED * dt, TURN_SPEED * dt);
        pose.facing = wrap(pose.facing + turn);
        if matches!(state, Look | Forage) {
            let scan = LOOK_ANGLE * libm::sinf(pose.phase * TAU);
            pose.aim = pose
                .position
                .offset(Point::heading(pose.facing + scan), size * GAP * units);
        }
    }
}

fn wrap(angle: f32) -> f32 {
    if angle > PI {
        angle - TAU
    } else if angle < -PI {
        angle + TAU
    } else {
        angle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Buttons;
    use crate::sim::gestures::Gestures;

    #[test]
    fn steady_paces_keep_their_gait_and_complete_strides() {
        for rate in [60, 144] {
            for speed in [30, 60, 120, 170, 200, 300, 450] {
                let mut bird = Bird::new(1, ChickenId(0), 0, Point::default(), Point::heading(0.));
                let mut g = Gestures::default();
                let mut cues = VecDeque::new();
                let mut switches = 0;
                let mut furthest = 0.;
                for i in 0..3 * rate {
                    let input = Input {
                        dt: 1. / rate as f32,
                        pointer: Point {
                            x: MEDIUM * GAP + (i * speed) as f32 / rate as f32,
                            y: 0.,
                        },
                        ..Input::default()
                    };
                    let old = bird.pose.behaviour;
                    bird.advance(&input, &g.sample(&input, 1.), MEDIUM, &mut cues);
                    if bird.pose.behaviour != old {
                        switches += 1;
                    }
                    if matches!(bird.pose.behaviour, Walk | Run) {
                        furthest = max(furthest, bird.pose.phase);
                    }
                }
                println!(
                    "{rate} Hz {speed} pt/s  {:.2} changes/s  phase {furthest:.3}",
                    switches as f32 / 3.
                );
                assert!(switches <= 3 && furthest > 0.9);
            }
        }
    }

    #[test]
    fn jitter_can_sleep_and_an_undrained_queue_is_bounded() {
        let mut bird = Bird::new(1, ChickenId(1), 0, Point::default(), Point::heading(0.));
        let mut g = Gestures::default();
        let mut cues = VecDeque::new();
        bird.rest = QUICK;
        for i in 0..600 {
            let input = Input {
                dt: 0.1,
                pointer: Point {
                    x: MEDIUM * GAP + (i / 40 % 2) as f32,
                    y: 0.,
                },
                ..Input::default()
            };
            bird.advance(&input, &g.sample(&input, 1.), MEDIUM, &mut cues);
        }
        assert_eq!(bird.pose.behaviour, Sleep);
        for i in 0..400 {
            let input = Input {
                dt: 0.1,
                pointer: Point {
                    x: MEDIUM * GAP,
                    y: 0.,
                },
                pressed: Buttons(u8::from(i % 3 == 0)),
                ..Input::default()
            };
            bird.advance(&input, &g.sample(&input, 1.), MEDIUM, &mut cues);
            if i == 0 {
                assert_eq!(bird.pose.behaviour, Crow);
            }
            assert!(cues.len() <= MAX_CUES);
        }
        assert_eq!(cues.len(), MAX_CUES);
    }

    #[test]
    fn crossing_a_narrow_gap_reaches_a_resting_spot() {
        use crate::{Rect, Screen};
        let screen = |x| Screen {
            frame: Rect {
                x,
                y: 0.,
                w: 800.,
                h: 600.,
            },
            units_per_point: 1.,
            pixels_per_unit: 1.,
        };
        for gap in [20., 30., 40., 50., 60., 70.] {
            let screens = [screen(0.), screen(800. + gap)];
            for x in 0..60 {
                let mut bird = Bird::new(
                    1,
                    ChickenId(0),
                    0,
                    Point { x: 630., y: 230. },
                    Point { x: 660., y: 230. },
                );
                let mut g = Gestures::default();
                let mut cues = VecDeque::new();
                let input = Input {
                    dt: 1. / 60.,
                    pointer: Point {
                        x: 800. + gap + x as f32,
                        y: 230.,
                    },
                    screens: &screens,
                    ..Input::default()
                };
                for _ in 0..300 {
                    bird.advance(&input, &g.sample(&input, 1.), MEDIUM, &mut cues);
                }
                assert!(
                    !matches!(bird.pose.behaviour, Walk | Run | Fly),
                    "gap {gap} x {x} {:?}",
                    bird.pose
                );
            }
        }
    }
}

#[cfg(test)]
mod tracks;
