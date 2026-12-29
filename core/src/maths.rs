//! The small amount of maths the rig needs.
//!
//! Everything that could differ between processors or systems (sine, cosine,
//! square root and friends) goes through the `libm` crate here, so a chicken
//! comes out the same on a Mac, on Windows and in the browser. Nothing else in
//! the core may call the standard library's versions; `clippy.toml` checks it.

use core::ops::{Add, Mul, Neg, Sub};

/// Pi, for turning degrees into radians.
pub use core::f32::consts::PI;

pub(crate) fn sin(x: f32) -> f32 {
    libm::sinf(x)
}

pub(crate) fn cos(x: f32) -> f32 {
    libm::cosf(x)
}

/// The standard library promises the exact result, rounded once, on every
/// system. Unlike the one from `libm`, the processor can do several at a time.
#[inline]
#[expect(clippy::disallowed_methods, reason = "this one is the same everywhere")]
pub(crate) fn sqrt(x: f32) -> f32 {
    x.sqrt()
}

pub(crate) fn degrees(d: f32) -> f32 {
    d * (PI / 180.0)
}

/// The smaller of two numbers. Written out because the standard library does
/// not promise which zero it returns for `0.0` and `-0.0`.
#[inline]
pub(crate) fn min(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// The larger of two numbers. See [`min`].
#[inline]
pub(crate) fn max(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

#[inline]
pub(crate) fn clamp(x: f32, low: f32, high: f32) -> f32 {
    max(low, min(high, x))
}

#[inline]
pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 0 below 0, 1 above 1, and an even ease between.
pub(crate) fn ease(t: f32) -> f32 {
    let t = clamp(t, 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The smaller of two distances, with the crease between them filled over a
/// width of about `k`. Returns the distance and how much of `b` is in it.
#[inline]
pub(crate) fn blend_min(a: f32, b: f32, k: f32) -> (f32, f32) {
    if k <= 0.0 {
        return if b < a { (b, 1.0) } else { (a, 0.0) };
    }
    let h = clamp(0.5 + 0.5 * (a - b) / k, 0.0, 1.0);
    (mix(a, b, h) - k * h * (1.0 - h), h)
}

/// The shortest way round from one angle to another, in radians.
pub(crate) fn turn_between(from: f32, to: f32) -> f32 {
    let full = 2.0 * PI;
    let mut d = libm::fmodf(to - from, full);
    if d > PI {
        d -= full;
    }
    if d < -PI {
        d += full;
    }
    d
}

/// A point or direction in three dimensions.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(from = "[f32; 3]")]
pub struct Vec3 {
    /// First coordinate.
    pub x: f32,
    /// Second coordinate.
    pub y: f32,
    /// Third coordinate, which is up everywhere in the rig.
    pub z: f32,
}

/// Shorthand for making a [`Vec3`].
pub const fn vec3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl From<[f32; 3]> for Vec3 {
    fn from([x, y, z]: [f32; 3]) -> Self {
        Self { x, y, z }
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        vec3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        vec3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        vec3(self.x * s, self.y * s, self.z * s)
    }
}

impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        vec3(-self.x, -self.y, -self.z)
    }
}

impl Vec3 {
    /// How far this point is from the origin.
    pub fn length(self) -> f32 {
        sqrt(self.dot(self))
    }

    pub(crate) fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub(crate) fn cross(self, o: Self) -> Self {
        vec3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    /// The same direction with length one, or `fallback` if there is none.
    pub(crate) fn unit_or(self, fallback: Self) -> Self {
        let l = self.length();
        if l > 1e-6 { self * (1.0 / l) } else { fallback }
    }

    pub(crate) fn mix(self, o: Self, t: f32) -> Self {
        self + (o - self) * t
    }

    /// Mirrors left and right.
    pub(crate) fn flip(self) -> Self {
        vec3(self.x, -self.y, self.z)
    }

    pub(crate) fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

/// A rotation, kept as the directions its three axes end up pointing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Turn {
    pub(crate) forward: Vec3,
    pub(crate) left: Vec3,
    pub(crate) up: Vec3,
}

impl Turn {
    /// Yaw turns toward the left, pitch lifts the front, roll drops the right.
    pub(crate) fn new(yaw: f32, pitch: f32, roll: f32) -> Self {
        let (sy, cy) = (sin(yaw), cos(yaw));
        let (sp, cp) = (sin(pitch), cos(pitch));
        let (sr, cr) = (sin(roll), cos(roll));
        let forward = vec3(cy * cp, sy * cp, sp);
        let flat_left = vec3(-sy, cy, 0.0);
        let flat_up = vec3(-cy * sp, -sy * sp, cp);
        Self {
            forward,
            left: flat_left * cr + flat_up * sr,
            up: flat_up * cr - flat_left * sr,
        }
    }

    pub(crate) fn apply(&self, p: Vec3) -> Vec3 {
        self.forward * p.x + self.left * p.y + self.up * p.z
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_keep_lengths_and_square_corners() {
        let turn = Turn::new(0.7, -0.4, 0.3);

        for axis in [turn.forward, turn.left, turn.up] {
            assert!((axis.length() - 1.0).abs() < 1e-5);
        }
        assert!(turn.forward.dot(turn.left).abs() < 1e-5);
        assert!(turn.forward.dot(turn.up).abs() < 1e-5);
        assert!(turn.left.dot(turn.up).abs() < 1e-5);
    }

    #[test]
    fn turning_takes_the_short_way_round() {
        assert!((turn_between(3.0, -3.0) - (2.0 * PI - 6.0)).abs() < 1e-5);
        assert!((turn_between(0.2, 0.5) - 0.3).abs() < 1e-6);
    }

    #[test]
    fn blending_far_apart_distances_changes_nothing() {
        assert!((blend_min(0.1, 5.0, 0.2).0 - 0.1).abs() < 1e-6);
        assert!((blend_min(5.0, 0.1, 0.2).0 - 0.1).abs() < 1e-6);
    }
}
