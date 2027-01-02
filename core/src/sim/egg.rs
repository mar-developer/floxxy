//! The egg owns its place and clock, even when the hen leaves.
use super::{
    Animation, ChickenId, Hatchling, Point, Rect, Stream, desktop::Desktop, motion, tuning::*,
};
use crate::maths::{ease, sin};
use std::f32::consts::TAU;

pub(super) struct Egg {
    pub id: u32,
    pub hen: ChickenId,
    origin: Point,
    roll: f32,
    /// Where the hen was when she laid it.
    nest: Point,
    pub age: f64,
    pub hatch: f64,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Shell {
    pub tilt: f32,
    pub crack: f32,
    pub split: f32,
}

impl Egg {
    pub fn lay(
        id: u32,
        hen: Animation,
        size: f32,
        desktop: &Desktop,
        seconds: f32,
        family: (&[Hatchling], &[Stream]),
        pointer: Point,
    ) -> Self {
        let (chicks, streams) = family;
        let scale = size * desktop.place(hen.position).units;
        let axis = Point::heading(hen.facing);
        let origin = hen.position.offset(axis, -motion::gap_for(axis, scale));
        // Seen end-on the hen would hide the egg. Roll it clear of her side.
        let roll = -axis.x.signum()
            * crate::maths::max(0., 0.56 * scale - (origin.x - hen.position.x).abs());
        let (origin, roll) = if chicks.is_empty() {
            (origin, roll)
        } else {
            // Reserve a clear patch beside the sleeping family. Roll out
            // from the hen on that side, never across a resting chick.
            let home = desktop.screen(hen.position);
            let first = chicks[0].bird.pose;
            let chick = size * super::catalog::rig(first.chicken).height()
                / super::catalog::rig(hen.chicken).height();
            let path =
                super::Trail::reserve(desktop, hen.position, size, chick, Some(first.position));
            let mut best = origin;
            let mut cost = f32::INFINITY;
            for radius in [0.78, 1.08, 1.48, 1.88] {
                for i in 0..16 {
                    let direction = Point::heading(TAU * i as f32 / 16.);
                    let p = hen.position.offset(direction, radius * scale);
                    if desktop.screen(p) != home {
                        continue;
                    }
                    let clipped = home.is_some_and(|index| {
                        let r = desktop.0[index].frame;
                        p.x - r.x < 0.22 * scale
                            || r.x + r.w - p.x < 0.22 * scale
                            || p.y - r.y < 0.36 * scale
                            || r.y + r.h - p.y < 0.12 * scale
                    });
                    let margin = chicks
                        .iter()
                        .map(|c| p.minus(c.bird.pose.position).length() / scale)
                        .fold(p.minus(pointer).length() / scale, crate::maths::min);
                    let area = Self::footprint(p, (p.x - hen.position.x) * 0.13, scale);
                    if path.is_some_and(|t| t.crosses(area))
                        || streams.iter().any(|stream| stream.crosses(area))
                    {
                        continue;
                    }
                    let score = 100. * crate::maths::max(0., EGG_GAP - margin)
                        + if clipped { 5. } else { 0. }
                        + radius
                        + 0.28 * direction.y.abs();
                    if score < cost {
                        best = p;
                        cost = score;
                    }
                }
            }
            let roll = (best.x - hen.position.x) * 0.13;
            (
                Point {
                    x: best.x - roll,
                    ..best
                },
                roll,
            )
        };
        Self {
            id,
            hen: hen.chicken,
            origin,
            roll,
            nest: hen.position,
            age: 0.,
            hatch: f64::from(seconds),
        }
    }

    /// Nobody waits beside an egg once the hen has gone, so it hatches soon and
    /// the hatchling can go after her. `size` is her length in points. Both
    /// places count where they are drawn, at the scale there: the screens may
    /// differ, and one may be gone.
    pub fn watch(&mut self, hen: Point, size: f32, desktop: &Desktop) {
        let far = |p| {
            let place = desktop.place(p);
            hen.minus(place.position).length() > LEAVE * size * place.units
        };
        let soon = self.age + f64::from(LEFT_ALONE);
        if soon < self.hatch && far(self.nest) && far(self.resting_place()) {
            self.hatch = soon;
        }
    }

    // Cover the whole roll, including the wobble, while the egg waits.
    fn footprint(end: Point, roll: f32, span: f32) -> Rect {
        Rect {
            x: end.x - crate::maths::max(roll, 0.) - 0.18 * span,
            y: end.y - 0.21 * span,
            w: 0.36 * span + roll.abs(),
            h: 0.42 * span,
        }
    }
    pub fn bounds(&self, span: f32) -> Rect {
        Self::footprint(self.resting_place(), self.roll, span)
    }

    pub fn resting_place(&self) -> Point {
        Point {
            x: self.origin.x + self.roll,
            ..self.origin
        }
    }

    pub fn position(&self) -> Point {
        Point {
            x: self.origin.x + self.roll * ease(self.age as f32 / LAY),
            ..self.origin
        }
    }

    pub fn frame(&self) -> (Shell, f32) {
        let since = (self.age - self.hatch) as f32;
        let t = (1. + since / WOBBLE).clamp(0., 1.);
        let pulse = sin(TAU * 3. * t);
        let shell = Shell {
            tilt: if t < 1. {
                0.42 * pulse * pulse * sin(TAU * 6. * t)
            } else {
                0.
            },
            crack: ease(1. + since / CRACK),
            split: (since / SHELL_FADE).clamp(0., 1.),
        };
        let active = since >= -WOBBLE || (self.roll != 0. && self.age < f64::from(LAY));
        (shell, if active { ACTIVE_STEP } else { SLEEP_STEP })
    }
}
