//! A hatchling has its own feet, stride, flight and stumble clock. Only its
//! destination and the time to tuck in depend on the hen.
use super::*;
use crate::{
    maths::ease,
    sim::{motion, play},
};

pub(in crate::sim) struct Hatchling {
    pub bird: Bird,
    age: f32,
    wake: f32,
    cheep_in: f32,
    peck_in: f32,
    standing: Option<(Point, Point, f32)>,
    pub side: f32,
    pub assigned: Option<Point>,
    rank: usize,
    startle_in: Option<f32>,
    startled: bool,
}

impl Hatchling {
    pub fn hatch(id: u32, hen: Animation, position: Point, seed: u64) -> Self {
        let breed = CHICKENS[hen.chicken.0 as usize].breed;
        let chick = CHICKENS
            .iter()
            .find(|c| c.breed == breed && c.body == Body::Chick)
            .expect("each breed has a chick");
        let mut bird = Bird::new(id, chick.id, seed, position, hen.position);
        let side = if bird.random() & 1 == 0 { 1. } else { -1. };
        bird.rest.settle = 0.;
        bird.rest.sleep = TUCK_TIME;
        Self {
            bird,
            side,
            assigned: None,
            rank: 0,
            startle_in: None,
            age: 0.,
            wake: 0.,
            cheep_in: CHEEP_INTERVAL,
            peck_in: POTTER,
            standing: None,
            startled: false,
        }
    }

    pub fn emerge(&self) -> f32 {
        ease(self.age / EMERGE)
    }

    pub fn join(&mut self, rank: usize) {
        self.rank = rank;
        if rank > 0 {
            self.bird.stride = self.bird.random() as f32 / u32::MAX as f32;
        }
    }

    pub fn quiet(&mut self) {
        self.cheep_in = CHEEP_INTERVAL;
    }

    fn destination(&mut self, hen: Animation, input: &Input, length: f32) -> Point {
        let desktop = Desktop(input.screens);
        let from = hen.position;
        let scale = desktop.place(from).units;
        let moving = matches!(hen.behaviour, Walk | Run | Fly | Drag);
        let tucked = matches!(hen.behaviour, Settle | Sleep);
        let gap = if moving {
            TRAIL
        } else if tucked {
            TUCK
        } else {
            BESIDE
        };
        let away = from.minus(input.pointer);
        let angle = if moving || away.length() < 0.1 {
            hen.facing + PI
        } else {
            libm::atan2f(away.y, away.x)
        };
        // Prefer a rear quarter over standing directly in the hen's shadow.
        // At a screen edge try the other side, then the rest of the circle.
        let rear = if tucked { 0.08 } else { 0.32 };
        let home = desktop.screen(from);
        let keep = !moving && !tucked;
        let best = if let Some(goal) = self.assigned {
            goal
        } else if keep
            && let Some((hen_at, spot, span)) = self.standing
            && hen_at == from
            && span == length * scale
            && desktop.place(spot).position == spot
            && desktop.screen(spot) == home
            && spot.minus(input.pointer).length() >= CLEARANCE * desktop.place(spot).units * length
        {
            // Small pointer corrections shouldn't move planted feet.
            spot
        } else {
            let mut best = from;
            let mut cost = f32::INFINITY;
            for offset in [
                rear, -rear, 0., 0.7, -0.7, 1.05, -1.05, 1.5, -1.5, 2.1, -2.1, 2.65, -2.65, PI,
            ] {
                let axis = Point::heading(angle + self.side * offset);
                let point = from.offset(axis, length * scale * gap);
                let place = desktop.place(point);
                let actual = place.position.minus(from).length() / (scale * length);
                let pointer_gap =
                    place.position.minus(input.pointer).length() / (place.units * length);
                let penalty = if pointer_gap < CLEARANCE { 10. } else { 0. };
                let crossing = if !moving && desktop.screen(place.position) != home {
                    4.
                } else {
                    0.
                };
                let score = crossing
                    + 8. * (actual - gap).abs()
                    + penalty
                    + 0.3 * axis.y.abs()
                    + (offset - rear).abs() * 0.35;
                if score < cost {
                    cost = score;
                    best = place.position;
                }
                if cost < 0.15 {
                    break;
                }
            }
            self.standing = keep.then_some((from, best, length * scale));
            best
        };
        // If we approach from the wrong side, round the hen and the
        // pecking spot in short arcs. Keep the usual route at a screen seam.
        let here = self.bird.pose.position;
        let delta = here.minus(from);
        let target = best.minus(from);
        let start = libm::atan2f(delta.y, delta.x);
        let turn = wrap(libm::atan2f(target.y, target.x) - start);
        if turn.abs() > 1.18 && desktop.waypoint(here, best) == best {
            let around = from.offset(
                Point::heading(start + turn.signum() * 0.72),
                DETOUR * length * scale,
            );
            if desktop.place(around).position == around && desktop.waypoint(here, around) == around
            {
                return around;
            }
        }
        best
    }

    pub fn advance(
        &mut self,
        hen: Animation,
        input: &Input,
        length: f32,
        size: f32,
        startled: bool,
        cues: &mut VecDeque<Cue>,
    ) -> f32 {
        let dt = input.dt;
        self.age += dt;
        self.cheep_in -= dt;
        let goal = self.destination(hen, input, length);
        let b = &mut self.bird;
        let old = b.pose.behaviour;
        let from = b.pose.position;
        let units = Desktop(input.screens).place(from).units;
        let distance = goal.minus(from).length() / units;
        let lag = if self.rank == 0 {
            hen.position.minus(from).length() / units
        } else {
            distance
        };
        let chasing = matches!(old, Walk | Run | Fly);
        let desktop = Desktop(input.screens);
        let catch_up = min(
            SHORT_FLIGHT,
            CATCH_UP * length * desktop.place(hen.position).units / units,
        );
        let moving = desktop.screen(from) != desktop.screen(goal)
            || distance
                > if self.assigned.is_some() && matches!(hen.behaviour, Settle | Sleep) {
                    0.1
                } else if chasing || lag * units > length * desktop.place(hen.position).units {
                    STOP
                } else {
                    min(WALK, length * 0.11)
                };
        b.age += dt;
        if startled {
            self.startle_in = Some(if self.assigned.is_some() {
                STARTLE_LAG * (self.rank + 1) as f32
            } else {
                0.
            });
        }
        if let Some(delay) = self.startle_in {
            if delay <= 0. {
                self.startled = true;
                self.startle_in = None;
            } else {
                self.startle_in = Some(delay - dt);
            }
        }
        let tucked = matches!(hen.behaviour, Settle | Sleep);
        if tucked {
            self.wake = WAKE_LAG + self.rank as f32 * 0.045;
        } else {
            self.wake = max(0., self.wake - dt);
        }
        // Measured speed straddles the walking limit due to rounding.
        // The hen's action is stable, even at her fastest walking pace.
        let hurrying = matches!(hen.behaviour, Run | Fly | Drag);
        if old == Look {
            self.peck_in = max(0., self.peck_in - dt);
        }
        let state = if self.age < EMERGE {
            Watch
        } else if old == Fly && self.startled {
            b.pending = Some(Request::Startle);
            Fly
        } else if self.startled {
            self.startled = false;
            b.pending = None;
            self.wake = 0.;
            Startle
        } else if old == Startle && b.age < STARTLE {
            Startle
        } else if !tucked && old == Sleep && self.wake > 0. {
            Sleep
        } else if old == Sleep && !tucked {
            b.stand_up = WAKE;
            Watch
        } else if b.stand_up > 0. {
            b.stand_up = max(0., b.stand_up - dt);
            Watch
        } else if old == Fly || (moving && lag >= catch_up) {
            Fly
        } else if old == Land && b.age < LAND && !moving {
            Land
        } else if old == Stumble && b.age < STUMBLE {
            Stumble
        } else if moving {
            if distance >= length * RUN_AFTER
                || (old == Run && (distance > length * WALK_AGAIN || hurrying))
                || (hurrying && (old == Land || distance > length * 0.4))
            {
                b.run(Body::Chick, dt)
            } else {
                Walk
            }
        } else if tucked {
            if old == Sleep || (old == Settle && hen.behaviour == Sleep && b.age >= TUCK_TIME) {
                Sleep
            } else {
                Settle
            }
        } else if (old == Peck && b.age < PECK)
            || (old == Watch && b.age >= WATCH + self.rank as f32 * 0.11)
            || (old == Look && self.peck_in <= 0. && matches!(hen.behaviour, Peck | Forage))
        {
            Peck
        } else if matches!(old, Peck | Look) {
            Look
        } else {
            Watch
        };
        if state != old {
            b.age = 0.;
            if state == Peck {
                self.peck_in = POTTER + self.rank as f32 * 0.47;
            }
            if matches!(state, Stumble | Startle) && self.rank == 0 && self.cheep_in <= 0. {
                play(cues, Sound::Cheep, CALL_GAIN);
                self.cheep_in = CHEEP_INTERVAL;
            }
        }
        // Once caught up, peck the ground at the hatchling's own feet.
        let aim = if matches!(state, Walk | Run | Fly) {
            goal
        } else if state == Sleep && old == Sleep && self.assigned.is_some() {
            b.pose.aim
        } else if self.assigned.is_some() && matches!(state, Settle | Sleep) {
            // The sleeping head turns back into the wing. Angle the body
            // so the tucked beak points in towards the hen.
            let angle = if from.x < hen.position.x {
                [-1.56, -1.9, -1.26][self.rank]
            } else {
                [0., 0.27, -0.16][self.rank]
            };
            let axis = Point::heading(angle);
            from.offset(axis, size * units)
        } else if state == Peck {
            let axis = Point::heading(b.pose.facing);
            from.offset(axis, motion::gap_for(axis, size * units))
        } else {
            hen.position
        };
        b.travel(
            &Input {
                dt,
                pointer: aim,
                screens: input.screens,
                ..Input::default()
            },
            state,
            size,
            goal,
            // The goal already includes the gap. Brake as we reach it.
            distance * (9. + 1.5 * self.rank as f32),
            hen.speed > 0.,
        );
        match b.pose.behaviour {
            Sleep if tucked => SLEEP_STEP,
            // Once tucked in, wait for the hen to finish settling.
            Settle if b.pose.phase >= 1. => SLEEP_STEP,
            Watch if self.age >= EMERGE && !b.waking() => WATCH_STEP,
            _ => ACTIVE_STEP,
        }
    }
}
