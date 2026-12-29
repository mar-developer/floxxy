//! Reserve places in hatch order. The older chicks keep their places
//! while the new chick steps out. Reconsider only when the scene changes.
use super::{
    Animation, Behaviour, Hatchling, Input, Point, Rect, Trail, desktop::Desktop, tuning::*,
};
use crate::maths::{max, min};
use std::f32::consts::{PI, TAU};

struct Resting {
    feet: Point,
    pointer: Point,
    frame: Option<Rect>,
    span: f32,
    tucked: bool,
    egg: Option<Point>,
    side: f32,
}

#[derive(Default)]
pub(super) struct Formation {
    last: Option<Resting>,
    places: [Point; MAX_HATCHLINGS],
}

impl Formation {
    pub fn goals(
        &mut self,
        hen: Animation,
        input: &Input,
        size: f32,
        chicks: &[Hatchling],
        egg: Option<Point>,
    ) -> [Point; MAX_HATCHLINGS] {
        let length = size * super::catalog::rig(hen.chicken).height();
        let desktop = Desktop(input.screens);
        let feet = hen.position;
        let span = length * desktop.place(feet).units;
        let side = chicks[0].side;
        let tucked = matches!(hen.behaviour, Behaviour::Settle | Behaviour::Sleep);
        let frame = desktop.screen(feet).map(|i| input.screens[i].frame);
        let scene = Resting {
            feet,
            pointer: input.pointer,
            span,
            side,
            egg,
            frame,
            tucked,
        };
        if let Some(old) = &self.last
            && old.still_fits(&scene, &self.places[..chicks.len()])
        {
            return self.places;
        }
        if matches!(
            hen.behaviour,
            Behaviour::Walk | Behaviour::Run | Behaviour::Fly | Behaviour::Drag
        ) {
            self.last = None;
            let behind = Point::heading(hen.facing + PI);
            let across = Point {
                x: -behind.y,
                y: behind.x,
            };
            return std::array::from_fn(|i| {
                let (gap, sway) = TRAIL_PLACES[i];
                desktop
                    .place(
                        feet.offset(behind, gap * span)
                            .offset(across, side * sway * span),
                    )
                    .position
            });
        }
        // The first chick picked its bed while it was still an only
        // chick. Build the rest of the row around those planted feet.
        let first = &chicks[0];
        let inherit =
            tucked && first.assigned.is_none() && first.bird.pose.behaviour == Behaviour::Sleep;
        if inherit {
            self.places[0] = first.bird.pose.position;
        }
        let start = usize::from(inherit);
        let path = if tucked {
            let chick = size * super::catalog::rig(first.bird.pose.chicken).height();
            Trail::reserve(
                &desktop,
                feet,
                length,
                chick,
                inherit.then_some(self.places[0]),
            )
            .map(|t| t.blocked(desktop.place(feet), chick))
        } else {
            None
        };
        for i in start..MAX_HATCHLINGS {
            self.places[i] = scene.spot(&self.places[..i], path);
        }
        self.last = Some(scene);
        self.places
    }
}

impl Rect {
    pub(super) fn contains(self, p: Point) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.x + self.w && p.y < self.y + self.h
    }
}

impl Resting {
    // A twitch can change the preferred side without waking the hen.
    // Give a standing hen room for a short correction too.
    fn still_fits(&self, next: &Self, places: &[Point]) -> bool {
        // Removing the screen bounds leaves every existing spot valid.
        if self.span != next.span
            || (next.frame.is_some() && self.frame != next.frame)
            || self.tucked != next.tucked
        {
            return false;
        }
        if self.tucked {
            return self.feet == next.feet;
        }
        next.pointer.minus(self.pointer).length() <= 0.4 * self.span
            && next.feet.minus(self.feet).length() <= 0.4 * self.span
            && places.iter().all(|p| {
                p.minus(next.pointer).length() >= CLEARANCE * self.span
                    && p.minus(next.feet).length() >= STAND_GAP * self.span
            })
    }

    fn inside(&self, p: Point) -> bool {
        self.frame.is_none_or(|r| {
            p.x - r.x >= 0.42 * self.span
                && r.x + r.w - p.x >= 0.42 * self.span
                && p.y - r.y >= 0.85 * self.span
                && r.y + r.h - p.y >= 0.20 * self.span
        })
    }
    fn spot(&self, older: &[Point], path: Option<Rect>) -> Point {
        let clear = |p| path.is_none_or(|t| !t.contains(p));
        let gap = if self.tucked { NEST } else { BESIDE };
        let spacing = if self.tucked { NEST_GAP } else { STAND_GAP };
        let away = self.feet.minus(self.pointer);
        let angle = libm::atan2f(away.y, away.x);
        // Curl up shoulder to shoulder, leaving a clear column above
        // each head. Prefer the side away from the pointer.
        if self.tucked {
            let side = if away.x.abs() < 0.01 {
                self.side
            } else {
                away.x.signum()
            };
            // If the eldest slept directly above or below the hen,
            // tuck the others into a row on her unoccupied flank.
            let split = older
                .first()
                .is_some_and(|p| (p.x - self.feet.x).abs() < 0.85 * self.span);
            let side = if split {
                (self.feet.x - older[0].x).signum()
            } else {
                side
            };
            let rank = older.len() - usize::from(split);
            for direction in [side, -side] {
                for y in [[0.07, 0.18, 0.09][rank], 0.45, -0.19, 0.7, -0.65, 1.04] {
                    let x = direction
                        * (NEST
                            + rank as f32 * NEST_GAP
                            + if split {
                                0.08
                            } else if y < 0. {
                                0.1
                            } else {
                                0.
                            });
                    let p = self.feet.offset(Point { x, y }, self.span);
                    if self.inside(p)
                        && clear(p)
                        && p.minus(self.pointer).length() >= CLEARANCE * self.span
                        && older
                            .iter()
                            .all(|q| p.minus(*q).length() >= (NEST_GAP - 0.02) * self.span)
                        && self
                            .egg
                            .is_none_or(|e| p.minus(e).length() >= EGG_GAP * self.span)
                        && (rank == 0
                            || older
                                .iter()
                                .any(|q| p.minus(*q).length() < 0.90 * self.span))
                    {
                        return p;
                    }
                }
            }
        }
        let preferred = [0.08, 0.88, -0.88][older.len()] * self.side;
        let mut best = self.feet;
        let mut cost = f32::INFINITY;
        // Search a few rings on the hen's own screen. At a corner a
        // chick can tuck beside a sibling on the next ring instead.
        for radius in [gap, 1.06, 1.27, 1.48, 1.72, 2.05] {
            for n in 0..24 {
                let offset = n as f32 * TAU / 24.;
                let axis = Point::heading(angle + preferred + offset);
                let p = self.feet.offset(axis, radius * self.span);
                if self.frame.is_some_and(|r| !r.contains(p)) {
                    continue;
                }
                let clipped = !self.inside(p);
                let distance = |q: Point| p.minus(q).length() / self.span;
                let nearest = older.iter().copied().map(distance).fold(radius, min);
                let pointer = max(0., CLEARANCE - distance(self.pointer));
                let egg = self.egg.map_or(0., |e| max(0., EGG_GAP - distance(e)));
                let turn = min(offset, TAU - offset);
                let score = 500. * pointer
                    + if clear(p) { 0. } else { 30. }
                    + 100. * (max(0., spacing - nearest) + egg)
                    + if clipped { 12. } else { 0. }
                    + turn * 0.46
                    + (radius - gap) * 1.4
                    + axis.y.abs() * 0.12
                    + max(0., nearest - gap) * 2.;
                if score < cost {
                    best = p;
                    cost = score;
                }
            }
            if cost < 0.3 {
                break;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests;
