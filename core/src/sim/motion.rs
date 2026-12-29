//! Convert a ground track into a pose about a local origin. The window carries
//! the translation. The head turns independently of the planted feet.
use super::{Animation, Behaviour, Behaviour::*, Body, Point, catalog::rig, tuning::*};
use crate::maths::{PI, cos, ease, max, min, mix, sin, turn_between};
use crate::view::{TILT_COS, TILT_SIN};
use crate::{Pose, Rig, Vec3, WingPose, vec3, walk_in_place};
use std::f32::consts::TAU;

pub(super) fn ground(d: Point) -> Point {
    Point {
        x: d.x,
        y: d.y / TILT_SIN,
    }
}

pub(super) fn gap_for(direction: Point, size: f32) -> f32 {
    size * GAP / max(ground(direction).length(), 1.)
}

fn angle(d: Point) -> f32 {
    libm::atan2f(d.y, d.x)
}

/// Only the last visible pose and the start of the current transition matter.
/// Taking a fresh snapshot on interruption also handles rapid changes of mind.
#[derive(Default)]
pub(super) struct Motion {
    last: Option<(Behaviour, Pose)>,
    from: Option<(Behaviour, Pose)>,
    pub restart: bool,
    blend: f32,
    duration: f32,
    last_lift: f32,
    sleep_origin: Option<f32>,
    pub sleep_tick: Option<u8>,
    picture_hz: f32,
    lead: f32,
}

impl Motion {
    pub fn blending(&self) -> bool {
        self.from.is_some()
    }

    // A display can alternate active refreshes and longer waits. Stay
    // on one grid through the slower steps, including zero-time updates.
    fn grid(&self, dt: f32) -> f32 {
        if dt > 0. {
            max(self.picture_hz, picture_rate(dt))
        } else {
            self.picture_hz
        }
    }

    // Use the same frame for beak contact and its sound.
    pub fn forage_grounded(&self, phase: f32, dt: f32) -> bool {
        let t = forage_phase(phase, self.grid(dt));
        (DIP_START + DIP_DURATION..=DIP_RISE).contains(&t)
    }

    // Sample only the repeating picture and return the sampling rate for
    // its blend. The behaviour clock and blend duration keep real time.
    fn sample_rest(&mut self, picture: &mut Animation, dt: f32) -> f32 {
        if self.last.is_none() {
            return 0.;
        }
        self.picture_hz = self.grid(dt);
        let grid = self.picture_hz;
        // The fast part of a peck crosses much of the head's height in
        // a few frames. Keep its timing, and the blend, within 1.4 ms.
        let fast = 3. * grid;
        let samples = match picture.behaviour {
            Watch => WATCH * grid,
            Peck => PECK * fast,
            Look => LOOK_SAMPLES,
            Forage => {
                picture.phase = forage_phase(picture.phase, grid);
                return fast;
            }
            _ => {
                self.picture_hz = 0.;
                return 0.;
            }
        };
        if samples > 0. {
            picture.phase = min(1., (picture.phase * samples).round() / samples);
        }
        fast
    }

    pub fn pose(&mut self, a: &Animation, size: f32, units: f32, dt: f32, laying: f32) -> Pose {
        let rig = rig(a.chicken);
        let target = ground(a.aim.minus(a.position));
        let heading = angle(ground(Point::heading(a.facing)));
        let lead = turn_between(angle(target), heading).clamp(-LEAD, LEAD);
        self.lead = mix(self.lead, lead, min(dt * 26., 1.));
        if self.lead.abs() < 0.001 {
            self.lead = 0.;
        }
        let mut picture = *a;
        let blend_hz = self.sample_rest(&mut picture, dt);
        let mut pose = action(
            rig,
            &picture,
            size,
            units,
            heading,
            self.lead,
            self.last_lift,
        );
        if laying > 0. {
            // Arch the back, raise the tail, then settle over the feet again.
            pose.body.shift.z += 0.09 * laying;
            pose.body.pitch -= 0.25 * laying;
            pose.tail.lift += 0.55 * laying;
            pose.head.place.z += 0.12 * laying;
            pose.eyes_open = laying;
        }
        if let Some((old, visible)) = self.last
            && (old != a.behaviour || self.restart)
        {
            self.restart = false;
            self.from = Some((old, visible));
            self.blend = 0.;
            self.duration = match a.behaviour {
                Click if old == Click => CONTACT * CLICK,
                Click | Drag => 0.05,
                Startle | Land | Stumble => 0.07,
                _ if old == Sleep => WAKE,
                _ => BLEND,
            };
        }
        if let Some((old, from)) = self.from {
            self.blend += dt;
            if self.blend >= self.duration {
                self.from = None;
            } else {
                // Only transitions into and out of a repeated peck can
                // recur. Keep a wake, landing or interruption continuous.
                let blend = if blend_hz > 0. && (old == Peck || a.behaviour == Peck) {
                    (self.blend * blend_hz).round() / blend_hz
                } else {
                    self.blend
                };
                let weight = ease(blend / self.duration);
                let mut blended = from.mix(&pose, weight);
                // The turn and flight height already have their own acceleration.
                blended.heading = pose.heading;
                if matches!(a.behaviour, Fly | Land | Startle) {
                    blended.lift = pose.lift;
                }
                pose = blended;
            }
        }
        self.last_lift = a.height;
        self.last = Some((a.behaviour, pose));
        // Keep the continuous pose above for an immediate wake or laying
        // blend. The letters and body share one clock so an uneven
        // refresh cannot move their samples out of step over time.
        self.sleep_tick = None;
        if a.behaviour != Sleep {
            self.sleep_origin = None;
        } else if !self.blending() {
            let origin = *self.sleep_origin.get_or_insert(a.phase);
            let ticks = f32::from(BREATH_FRAMES);
            let tick = ((a.phase - origin) * ticks).round().rem_euclid(ticks);
            self.sleep_tick = Some(tick as u8);
            if laying == 0. {
                let frames = (BREATH / SLEEP_STEP).round();
                let phase = (origin + (tick * frames / ticks).round() / frames).rem_euclid(1.);
                pose = sleeping(rig, phase);
                pose.heading = heading;
            }
        }
        pose
    }
}

// Use a multiple of 20, 30 and 60 Hz for ordinary refresh rates. On
// faster displays use a finer grid, without chasing small timer errors.
fn picture_rate(dt: f32) -> f32 {
    if dt < 1. / 180. {
        240.
    } else if dt < 1. / 132. {
        144.
    } else {
        120.
    }
}

fn forage_phase(phase: f32, grid: f32) -> f32 {
    let samples = FORAGE_CYCLE * min(grid, 144.);
    if samples == 0. {
        return phase;
    }
    let tick = phase * samples;
    let mut frame = tick.round();
    // Keep the full resolution through the fast dip and rise.
    if samples > FORAGE_SAMPLES && !(DIP_START..=DIP_RISE + DIP_RETURN).contains(&(frame / samples))
    {
        frame = 2. * (tick / 2.).round();
    }
    min(1., frame / samples)
}

fn wings(p: &mut Pose, open: f32, flap: f32, sweep: f32) {
    p.wings = [WingPose { open, flap, sweep }; 2];
}

fn leg(rig: &Rig) -> f32 {
    let (upper, lower) = rig.leg_lengths();
    upper + lower
}

pub(super) fn stride(rig: &Rig, running: bool) -> f32 {
    leg(rig) * if running { RUN_STRIDE } else { WALK_STRIDE }
}

fn gait(rig: &Rig, t: f32, run: bool) -> Pose {
    let mut p = walk_in_place(rig, t);
    let body = rig.chicken().body;
    let h = rig.height();
    let leg = leg(rig);
    let beat = sin(t * TAU);
    let planted = if run { RUN_PLANT } else { WALK_PLANT };
    let reach = stride(rig, run) * planted;
    // While planted, cancel exactly the distance travelled along the track.
    // During recovery bring the foot around in a high arc, toes trailing.
    p.feet = rig.rest_pose().feet;
    for (foot, offset) in p.feet.iter_mut().zip([0., 0.5]) {
        let phase = (t + offset) % 1.;
        let swing = max((phase - planted) / (1. - planted), 0.);
        let up = sin(PI * swing);
        let x = if phase < planted {
            0.5 - phase / planted
        } else {
            ease(swing) - 0.5
        };
        foot.place.x = reach * x;
        foot.place.z = leg * up * if run { 0.39 } else { 0.25 };
        foot.pitch = -up * (1. - swing);
        foot.curl = 0.65 * up;
    }
    let bounce = sin(2. * TAU * t);
    p.body.shift.z -= 0.045 * leg;
    if run {
        p.body.shift.z -= leg * (0.06 + 0.045 * bounce);
        p.body.pitch -= 0.18;
        p.head.place = p.head.place + vec3(0.10, 0., -0.08 + bounce * 0.018) * h;
        p.tail.lift -= 0.15;
        wings(&mut p, 0.72, 0.34 + 0.88 * beat, -0.24);
    }
    match body {
        Body::Chick => {
            p.body.roll -= 0.12 * beat;
            p.head.roll = 0.14 * beat;
            p.head.place.y += 0.045 * h * beat;
            p.head.place.z += 0.022 * h * bounce;
        }
        Body::Rooster => {
            p.body.pitch += 0.095;
            p.head.pitch += 0.09;
            p.head.place.z += 0.03 * h;
            p.tail.swing = -0.09 * beat;
        }
        Body::Hen => p.head.roll = 0.03 * beat,
    }
    p
}

pub(super) fn picker(rig: &Rig, phase: f32) -> Pose {
    let mut p = gait(rig, (phase * PICKER_STEPS).rem_euclid(1.), false);
    p.heading = phase * TAU;
    p.head.yaw = -0.14;
    p
}

fn breath(t: f32) -> f32 {
    ease((t - 0.07) / 0.36) * (1. - ease((t - 0.55) / 0.38))
}

fn sleeping(rig: &Rig, t: f32) -> Pose {
    rest(rig, breath(t))
}

fn rest(rig: &Rig, breath: f32) -> Pose {
    let mut p = rig.rest_pose();
    let h = rig.height();
    let leg = leg(rig);
    let down = match rig.chicken().body {
        Body::Rooster => 0.77,
        Body::Hen => 0.62,
        Body::Chick => 0.46,
    };
    p.body.shift.z = -down * leg + 0.012 * h * breath;
    p.body.puff = 0.63 + 0.37 * breath;
    p.head.place = vec3(0.045, -0.105, 0.55 + 0.015 * breath) * h;
    p.head.yaw = -2.43;
    p.head.pitch = -0.37;
    p.eyes_open = 0.;
    p.tail.lift = -0.31 + 0.025 * breath;
    for foot in &mut p.feet {
        foot.place.x = -0.06 * h;
        foot.place.y *= 0.28;
        foot.place.z = 0.11 * h;
        foot.curl = 1.;
    }
    p
}

fn touch(rig: &Rig, mut p: Pose, target: Vec3, amount: f32, tug: bool) -> Pose {
    let h = rig.height();
    let mut down = p;
    down.body.pitch = if tug { -0.32 } else { -0.56 };
    down.body.shift.z = if tug { -0.068 * h } else { -0.055 * h };
    down.head.pitch = if tug { -0.68 } else { -1.02 };
    down.head.yaw = libm::atan2f(target.y, target.x);
    down.head.roll = 0.;
    down.head.place = rig.head_place_for_beak(&down.head, target);
    down.tail.lift = -0.17;
    if !tug {
        down.eyes_open = 0.48;
    }
    p = p.mix(&down, amount);
    p
}

fn action(
    rig: &Rig,
    a: &Animation,
    size: f32,
    units: f32,
    heading: f32,
    lead: f32,
    last_lift: f32,
) -> Pose {
    let h = rig.height();
    let leg = leg(rig);
    let t = a.phase;
    let beat = sin(TAU * t);
    let arc = sin(PI * t);
    let mut p = rig.rest_pose();
    let body = rig.chicken().body;
    let proud = body == Body::Rooster;
    let quick = body == Body::Chick;
    let view = rig.view_for_height(size, 1.);
    let delta = a.aim.minus(a.position);
    let target = view.to_ground([delta.x / units, delta.y / units]);
    p.heading = heading;
    match a.behaviour {
        Walk | Run => p = gait(rig, t, a.behaviour == Run),
        Fly => {
            let air = min(a.height / (size * ALTITUDE), 1.);
            let descending = a.height < last_lift;
            let flare = if descending { 1. - air } else { 0. };
            p.body.pitch = 0.32 - 0.42 * air;
            p.head.place = p.head.place + vec3(0.13, 0., -0.11) * (air * h);
            p.head.pitch = -0.18 * air;
            p.tail.lift = -0.37;
            p.tail.spread = 1.42;
            wings(
                &mut p,
                1.,
                mix(0.25 + 0.84 * cos(TAU * t), 0.56, flare),
                -0.08 + 0.38 * flare,
            );
            for foot in &mut p.feet {
                foot.place.x = leg * (0.27 * flare - 0.59 * air);
                foot.place.z = 0.42 * leg * air;
                foot.pitch = 0.26 * flare - 0.8 * air;
                foot.curl = air;
            }
        }
        Land => {
            let fold = 1. - ease(t);
            p.body.pitch = 0.31 * fold - 0.21 * arc;
            p.body.shift.z = -0.29 * leg * arc;
            p.head.place.z -= 0.21 * leg * arc;
            p.tail.spread += 0.45 * fold;
            wings(&mut p, fold, 0.52, 0.27);
        }
        Watch => {
            p.head.pitch = if proud { -0.12 } else { -0.28 };
            p.head.roll = arc * if quick { 0.29 } else { 0.15 };
            p.head.place.z -= 0.04 * h * ease(t);
            p.body.pitch = if proud { 0.09 } else { 0. };
        }
        Peck | Click | Drag => {
            let tug = a.behaviour == Drag;
            let sharp = a.behaviour == Click;
            let amount = if tug {
                1.
            } else {
                let start = if sharp { 0.08 } else { 0.16 };
                ease((t - start) / (CONTACT - start)) * (1. - ease((t - RELEASE) / (1. - RELEASE)))
            };
            if tug {
                let pull = sin(PI * max((t - GRIP) / (1. - GRIP), 0.));
                let pull = pull * pull;
                p.body.shift.x = -(0.01 + 0.05 * pull) * h;
                p.body.roll = 0.10 * pull;
                wings(&mut p, 0.42 + 0.19 * pull, 0.7, -0.18);
                for foot in &mut p.feet {
                    foot.place.x += 0.075 * leg * pull;
                }
            } else {
                p.head.pitch = -0.22;
                p.head.place.x -= 0.04 * h * (1. - amount) * arc;
            }
            p = touch(rig, p, p.from_world(target), amount, tug);
        }
        Startle => {
            let spread = ease(arc * 2.);
            p.body.puff = spread;
            p.body.pitch = 0.24 * arc;
            p.head.place = p.head.place + vec3(-0.06, 0., 0.086) * (arc * h);
            p.head.beak_open = spread;
            p.tail.spread += 0.5 * spread;
            wings(&mut p, spread, 0.42 + 0.72 * sin(3. * TAU * t), 0.17);
            for (foot, sign) in p.feet.iter_mut().zip([1., -1.]) {
                foot.place.x += 0.11 * h * arc * sign;
                foot.place.z += 0.09 * h * arc;
                foot.curl = 0.74 * arc;
            }
        }
        Scratch => {
            let sign = a.scratch_direction as f32;
            let foot = &mut p.feet[usize::from(sign > 0.)];
            let sweep = sin(TAU * t);
            foot.place.x += sign * 0.38 * leg * sweep;
            foot.place.z = leg * 0.24 * sweep.abs();
            foot.pitch = -0.7 * sweep.abs();
            p.body.pitch = -0.20 * arc;
            p.body.shift = vec3(0., sign * 0.047, -0.04) * (h * arc);
            p.head.pitch = -0.55 * arc;
            p.head.place.z -= 0.12 * h * arc;
            p.tail.swing = sign * 0.16 * sweep;
        }
        Look => {
            p.head.yaw = 1.03 * beat;
            p.head.roll = 0.26 * sin(2. * TAU * t);
            p.head.place.y += beat * 0.064 * h;
            p.head.place.z += arc * 0.047 * h;
            p.body.yaw = 0.18 * beat;
        }
        Forage => {
            let down =
                ease((t - DIP_START) / DIP_DURATION) * (1. - ease((t - DIP_RISE) / DIP_RETURN));
            p.head.pitch = -0.47;
            p.head.place.z -= 0.13 * h;
            p.head.yaw = 0.53 * beat;
            p = touch(rig, p, vec3(0.52, 0.15 * beat, 0.) * h, down, false);
        }
        Settle => {
            let tucked = rest(rig, 0.);
            let mut seated = tucked;
            seated.head = p.head;
            seated.head.place.z -= 0.66 * leg;
            seated.eyes_open = 0.55;
            p = p
                .mix(&seated, ease(t * 2.))
                .mix(&tucked, ease((t - 0.47) / 0.53));
        }
        Sleep => p = sleeping(rig, t),
        Crow => {
            let call = ease(t / 0.35) * (1. - ease((t - 0.76) / 0.24));
            p.body.pitch = 0.28 * call;
            p.head.place.z += 0.12 * h * call;
            p.head.pitch = 0.82 * call;
            p.head.beak_open = call * (0.88 + 0.12 * sin(4. * TAU * t));
            p.eyes_open = 1. - call;
            p.body.puff = call;
        }
        Stumble => {
            let trip = ease(t / 0.34) * (1. - ease((t - 0.45) / 0.55));
            p.body.pitch = -0.62 * trip;
            p.body.roll = 0.38 * arc;
            p.body.shift.z = -0.25 * leg * trip;
            p.head.place = p.head.place + vec3(0.22, 0., -0.38) * (h * trip);
            p.head.pitch = -0.89 * trip;
            p.eyes_open = 1. - trip;
            p.feet[0].place.x -= 0.49 * leg * arc;
            wings(&mut p, 0.92 * arc, 0.78, 0.12);
            p.wings[1].flap = -0.25;
        }
    }
    p.heading = heading;
    p.lift = a.height * h * TILT_COS / size;
    if matches!(a.behaviour, Watch | Walk | Run | Fly | Land) {
        p.head.yaw += lead;
        p.head.place.y += 0.095 * h * lead;
        p.body.yaw += 0.18 * lead;
        p.tail.swing -= 0.16 * lead;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ChickenId, Side};

    #[test]
    fn forage_fits_its_budget_without_skipping_the_dip() {
        let mut sim = crate::Sim::new(crate::Config::default());
        sim.step(&crate::Input::default());
        let mut a = *sim.animations().next().unwrap();
        a.behaviour = Forage;
        for hz in [60., 120., 144., 240.] {
            let mut motion = Motion::default();
            motion.pose(&a, 60., 1., 1. / hz, 0.);
            let mut last = -1.;
            let mut count = 0;
            let samples = FORAGE_CYCLE * min(picture_rate(1. / hz), 144.);
            for i in 0..=4096 {
                a.phase = i as f32 / 4096.;
                let full = (a.phase * samples).round() / samples;
                motion.sample_rest(&mut a, 1. / hz);
                assert!(a.phase >= last);
                if (DIP_START..=DIP_RISE + DIP_RETURN).contains(&full) {
                    assert_eq!(a.phase, full);
                }
                count += usize::from(a.phase != last);
                last = a.phase;
            }
            assert!(count <= FORAGE_SAMPLES as usize + 1);
        }
    }

    #[test]
    fn closed_beak_reaches_the_pointer_on_the_tilted_ground() {
        for id in 0..crate::Sim::catalog().len() as u16 {
            let rig = rig(ChickenId(id));
            for direction in 0..16 {
                let facing = direction as f32 * TAU / 16.;
                let d = Point::heading(facing);
                let position = Point { x: -580., y: -220. };
                let size = 60. * rig.height();
                let aim = position.offset(d, gap_for(d, size * 1.25));
                for behaviour in [Peck, Click, Drag] {
                    let a = Animation {
                        id: 1,
                        chicken: ChickenId(id),
                        position,
                        facing,
                        height: 0.,
                        behaviour,
                        phase: 0.5,
                        speed: 0.,
                        aim,
                        scratch_direction: 0,
                    };
                    let p = Motion::default().pose(&a, size, 1.25, 0.05, 0.);
                    let tip =
                        rig.head_place(&p) - rig.head_place_for_beak(&p.head, Vec3::default());
                    let [x, y] = rig.view_for_height(size, 1.).to_desktop(p.to_world(tip));
                    let error = position.offset(Point { x, y }, 1.25).minus(aim).length();
                    assert!(
                        error < 0.001,
                        "{id} {behaviour:?} heading {direction} error {error}"
                    );
                }
            }
        }
    }

    #[test]
    fn both_feet_stay_down_through_the_pull() {
        for info in crate::Sim::catalog() {
            let r = rig(info.id);
            for i in 0..=40 {
                let a = Animation {
                    id: 1,
                    chicken: info.id,
                    position: Point::default(),
                    facing: 0.,
                    height: 0.,
                    behaviour: Drag,
                    phase: i as f32 / 40.,
                    speed: 0.,
                    aim: Point {
                        x: 60. * r.height() * GAP,
                        y: 0.,
                    },
                    scratch_direction: 0,
                };
                let p = action(r, &a, 60. * r.height(), 1., 0., 0., 0.);
                for side in [Side::Left, Side::Right] {
                    let foot = r.leg(&p, side).foot;
                    assert!(foot.z.abs() < 0.0001, "{} {i} {foot:?}", info.name);
                }
            }
        }
    }

    #[test]
    fn planted_feet_hold_their_ground() {
        for id in 0..crate::Sim::catalog().len() as u16 {
            let rig = rig(ChickenId(id));
            for run in [false, true] {
                let duration = if run { RUN_PLANT } else { WALK_PLANT };
                let mut origin = None;
                for i in 0..=24 {
                    let t = duration * i as f32 / 24.;
                    let p = gait(rig, t, run);
                    let foot = rig.leg(&p, Side::Left).foot;
                    let x = foot.x + stride(rig, run) * t;
                    let start = *origin.get_or_insert(x);
                    assert!(
                        foot.z.abs() < 0.0001 && (x - start).abs() < 0.0001,
                        "{id} run={run} t={t} {foot:?}"
                    );
                }
            }
        }
    }
}
