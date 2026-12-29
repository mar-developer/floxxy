//! A pose: plain data that says where every part of a chicken is.
//!
//! Behaviours make poses, the rig turns a pose into volumes, and the drawing
//! turns volumes into a picture. A pose knows nothing about time.
//!
//! # Directions
//!
//! The ground is a flat plane. On it, `x` points right on the screen, `y`
//! points down the screen (toward the viewer) and `z` points up off the ground.
//!
//! Most of a pose is given in the *chicken's own frame*: `x` is forward, `y` is
//! to the chicken's left and `z` is up, measured from the spot on the ground
//! under the middle of the chicken. Lengths are in rig units: a hen is about
//! one unit tall.

use crate::maths::{Vec3, cos, mix, sin, turn_between, vec3};

/// Which side of the chicken something is on. It indexes the pairs in a
/// [`Pose`], such as `pose.feet[Side::Left as usize]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The chicken's own left.
    Left = 0,
    /// The chicken's own right.
    Right = 1,
}

/// Where everything is. Angles are in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The spot on the ground the chicken stands over: `x` right, `y` down the
    /// screen.
    pub place: [f32; 2],
    /// Which way the chicken faces. 0 is right, a quarter turn (pi / 2) is
    /// toward the viewer, and it goes on clockwise as seen on the screen.
    pub heading: f32,
    /// How far the whole chicken is off the ground, for hops and flight. The
    /// shadow stays on the ground.
    pub lift: f32,
    /// The body.
    pub body: BodyPose,
    /// The head. The neck is worked out from it.
    pub head: HeadPose,
    /// Left wing, then right wing.
    pub wings: [WingPose; 2],
    /// Left foot, then right foot. The legs are worked out from them.
    pub feet: [FootPose; 2],
    /// The tail.
    pub tail: TailPose,
    /// 1 is wide open, 0 is shut.
    pub eyes_open: f32,
}

/// How the body sits, relative to standing at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyPose {
    /// Moves the body forward, left and up. Lower it to sit down.
    pub shift: Vec3,
    /// Tips the breast up (positive) or down (negative).
    pub pitch: f32,
    /// Leans the body over to its right (positive) or left (negative).
    pub roll: f32,
    /// Turns the body against the feet, to the left (positive) or right.
    pub yaw: f32,
    /// Fluffs up the feathers. 0 is sleek, 1 is as round as it gets.
    pub puff: f32,
}

/// Where the head is and which way it looks, in the chicken's own frame. It
/// does not tip with the body, because a chicken keeps its head steady.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadPose {
    /// The middle of the head. If the neck cannot reach, the head stops short.
    pub place: Vec3,
    /// Looks to the left (positive) or right (negative).
    pub yaw: f32,
    /// Looks up (positive) or down (negative).
    pub pitch: f32,
    /// Tilts the head over to its right (positive) or left (negative).
    pub roll: f32,
    /// 0 is shut, 1 is wide open.
    pub beak_open: f32,
}

/// How one wing is held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WingPose {
    /// 0 is folded against the body, 1 is fully open.
    pub open: f32,
    /// The angle of the open wing: 0 is level, positive is raised. It counts
    /// for less as the wing folds.
    pub flap: f32,
    /// Swings the open wing forward (positive) or back (negative).
    pub sweep: f32,
}

/// Where one foot should be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootPose {
    /// The middle of the foot, in the chicken's own frame. `z` is 0 on the
    /// ground. If the leg cannot reach, the foot stops short.
    pub place: Vec3,
    /// Turns the toes out to the left (positive) or right (negative).
    pub yaw: f32,
    /// Tips the toes down (negative), as when the heel lifts, or up.
    pub pitch: f32,
    /// 0 is spread flat, 1 is gathered up.
    pub curl: f32,
}

/// How the tail is held, relative to rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TailPose {
    /// Raises (positive) or drops (negative) the tail.
    pub lift: f32,
    /// How far the feathers fan out: 1 is the resting fan, 0 is shut, 1.5 is
    /// wide open.
    pub spread: f32,
    /// Swings the tail to the left (positive) or right (negative).
    pub swing: f32,
}

impl Pose {
    /// Whether every number in it is a real one.
    pub(crate) fn is_finite(&self) -> bool {
        let Self {
            place,
            heading,
            lift,
            body,
            head,
            wings,
            feet,
            tail,
            eyes_open,
        } = self;
        let spots = [body.shift, head.place, feet[0].place, feet[1].place];
        let wings = wings.iter().flat_map(|w| [w.open, w.flap, w.sweep]);
        let feet = feet.iter().flat_map(|f| [f.yaw, f.pitch, f.curl]);
        spots.into_iter().all(Vec3::is_finite)
            && [place[0], place[1], *heading, *lift, *eyes_open]
                .into_iter()
                .chain([body.pitch, body.roll, body.yaw, body.puff])
                .chain([head.yaw, head.pitch, head.roll, head.beak_open])
                .chain([tail.lift, tail.spread, tail.swing])
                .chain(wings)
                .chain(feet)
                .all(f32::is_finite)
    }

    /// Where a point in the chicken's own frame is in the world.
    pub fn to_world(&self, p: Vec3) -> Vec3 {
        let (s, c) = (sin(self.heading), cos(self.heading));
        vec3(
            self.place[0] + p.x * c + p.y * s,
            self.place[1] + p.x * s - p.y * c,
            self.lift + p.z,
        )
    }

    /// Where a point in the world is in the chicken's own frame. Use it to keep
    /// a foot planted while the body moves on, or to aim the beak at a spot.
    pub fn from_world(&self, p: Vec3) -> Vec3 {
        let (s, c) = (sin(self.heading), cos(self.heading));
        let (dx, dy) = (p.x - self.place[0], p.y - self.place[1]);
        vec3(dx * c + dy * s, dx * s - dy * c, p.z - self.lift)
    }

    /// The pose part of the way from this one to another. `t` is 0 for this
    /// pose and 1 for the other. The heading takes the short way round.
    pub fn mix(&self, to: &Self, t: f32) -> Self {
        let m = |a: f32, b: f32| mix(a, b, t);
        let wing = |a: &WingPose, b: &WingPose| WingPose {
            open: m(a.open, b.open),
            flap: m(a.flap, b.flap),
            sweep: m(a.sweep, b.sweep),
        };
        let foot = |a: &FootPose, b: &FootPose| FootPose {
            place: a.place.mix(b.place, t),
            yaw: m(a.yaw, b.yaw),
            pitch: m(a.pitch, b.pitch),
            curl: m(a.curl, b.curl),
        };
        Self {
            place: [m(self.place[0], to.place[0]), m(self.place[1], to.place[1])],
            heading: self.heading + turn_between(self.heading, to.heading) * t,
            lift: m(self.lift, to.lift),
            body: BodyPose {
                shift: self.body.shift.mix(to.body.shift, t),
                pitch: m(self.body.pitch, to.body.pitch),
                roll: m(self.body.roll, to.body.roll),
                yaw: m(self.body.yaw, to.body.yaw),
                puff: m(self.body.puff, to.body.puff),
            },
            head: HeadPose {
                place: self.head.place.mix(to.head.place, t),
                yaw: m(self.head.yaw, to.head.yaw),
                pitch: m(self.head.pitch, to.head.pitch),
                roll: m(self.head.roll, to.head.roll),
                beak_open: m(self.head.beak_open, to.head.beak_open),
            },
            wings: [
                wing(&self.wings[0], &to.wings[0]),
                wing(&self.wings[1], &to.wings[1]),
            ],
            feet: [
                foot(&self.feet[0], &to.feet[0]),
                foot(&self.feet[1], &to.feet[1]),
            ],
            tail: TailPose {
                lift: m(self.tail.lift, to.tail.lift),
                spread: m(self.tail.spread, to.tail.spread),
                swing: m(self.tail.swing, to.tail.swing),
            },
            eyes_open: m(self.eyes_open, to.eyes_open),
        }
    }
}
