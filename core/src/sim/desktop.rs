use super::{Point, Screen};
use crate::maths::{max, min};

impl Point {
    pub(super) fn offset(self, by: Self, amount: f32) -> Self {
        Self {
            x: self.x + by.x * amount,
            y: self.y + by.y * amount,
        }
    }

    pub(super) fn minus(self, other: Self) -> Self {
        self.offset(other, -1.0)
    }

    pub(super) fn length(self) -> f32 {
        libm::sqrtf(self.x * self.x + self.y * self.y)
    }

    pub(super) fn direction(self, fallback: f32) -> Self {
        let distance = self.length();
        if distance < 0.0001 {
            Self::heading(fallback)
        } else {
            Self {
                x: self.x / distance,
                y: self.y / distance,
            }
        }
    }

    pub(super) fn heading(angle: f32) -> Self {
        Self {
            x: libm::cosf(angle),
            y: libm::sinf(angle),
        }
    }

    pub(super) fn valid(self) -> bool {
        // Keep squared lengths finite even for broken input from a host.
        self.x.abs() <= 1e15 && self.y.abs() <= 1e15
    }
}

#[derive(Clone, Copy)]
pub(super) struct Place {
    pub position: Point,
    pub units: f32,
    pub pixels: f32,
}

pub(super) struct Desktop<'a>(pub &'a [Screen]);

impl Desktop<'_> {
    // Project onto the nearest display. Right and bottom belong to the next
    // screen. Leave a subpixel margin when projecting from outside so that
    // subtracting and re-adding the window radius cannot round onto the edge.
    pub fn place(&self, p: Point) -> Place {
        let mut best = Place {
            position: p,
            units: 1.0,
            pixels: 1.0,
        };
        let mut nearest = f32::INFINITY;
        for screen in self.0 {
            let r = screen.frame;
            let end = Point {
                x: r.x + r.w,
                y: r.y + r.h,
            };
            if !end.valid()
                || !Point::valid(Point { x: r.x, y: r.y })
                || end.x <= r.x
                || end.y <= r.y
            {
                continue;
            }
            let project = |v: f32, start: f32, end: f32| {
                if v >= end {
                    max(min(end - 0.01, end.next_down()), start)
                } else {
                    max(v, start)
                }
            };
            let position = Point {
                x: project(p.x, r.x, end.x),
                y: project(p.y, r.y, end.y),
            };
            let d = position.minus(p).length();
            if d < nearest || position == p {
                nearest = d;
                best = Place {
                    position,
                    units: scale(screen.units_per_point),
                    pixels: if (0.1..=10.).contains(&screen.units_per_point)
                        && (0.1..=10.).contains(&screen.pixels_per_unit)
                    {
                        screen.pixels_per_unit
                    } else {
                        0.
                    },
                };
                if position == p {
                    break;
                }
            }
        }
        best
    }

    // Try the normal approach using the scale under the proposed feet.
    // At a seam neither scale may give an exact fixed point. In that case
    // stop just inside the higher-density screen, within beak reach.
    pub fn behind(&self, target: Point, direction: Point, size: f32) -> Point {
        let start = self.place(target);
        let mut best = target;
        let mut clearance = 0.;
        for axis in [
            direction,
            Point {
                x: -direction.y,
                y: direction.x,
            },
            Point {
                x: direction.y,
                y: -direction.x,
            },
            Point {
                x: -direction.x,
                y: -direction.y,
            },
            Point { x: 1., y: 0. },
            Point { x: -1., y: 0. },
            Point { x: 0., y: 1. },
            Point { x: 0., y: -1. },
        ] {
            let gap = super::motion::gap_for(axis, size);
            let ideal = target.offset(axis, -gap * start.units);
            let feet = self.place(ideal);
            let corrected = target.offset(axis, -gap * feet.units);
            let check = self.place(corrected);
            if check.position == corrected && check.units == feet.units {
                return corrected;
            }
            if ideal == feet.position && corrected == check.position {
                let mut near = 0.;
                let mut far = gap * max(start.units, feet.units);
                for _ in 0..16 {
                    let d = (near + far) * 0.5;
                    let mid = target.offset(axis, -d);
                    let place = self.place(mid);
                    if place.position == mid && d <= gap * place.units {
                        near = d;
                    } else {
                        far = d;
                    }
                }
                if near > 0. {
                    return target.offset(axis, -near);
                }
            }
            let d = feet.position.minus(target).length();
            if d > clearance && d <= gap * feet.units {
                best = feet.position;
                clearance = d;
            }
        }
        best
    }

    // When a third screen bridges two others, cross the bridge rather
    // than following a straight line through an uncovered part of the desktop.
    // Walk backwards from the destination so the first hop is known on arrival.
    fn first_hop(&self, start: usize, end: usize) -> usize {
        let adjacent = |i: usize, j: usize| {
            let a = self.0[i].frame;
            let b = self.0[j].frame;
            (a.x + a.w == b.x || b.x + b.w == a.x) && max(a.y, b.y) < min(a.y + a.h, b.y + b.h)
                || (a.y + a.h == b.y || b.y + b.h == a.y)
                    && max(a.x, b.x) < min(a.x + a.w, b.x + b.w)
        };
        if self.0.len() < 3 || adjacent(start, end) {
            return end;
        }
        let mut seen = vec![false; self.0.len()];
        let mut queue = std::collections::VecDeque::from([end]);
        seen[end] = true;
        while let Some(i) = queue.pop_front() {
            if adjacent(start, i) {
                return i;
            }
            for (j, used) in seen.iter_mut().enumerate() {
                if !*used && adjacent(i, j) {
                    *used = true;
                    queue.push_back(j);
                }
            }
        }
        end
    }

    pub fn screen(&self, p: Point) -> Option<usize> {
        self.0.iter().position(|s| {
            let r = s.frame;
            (r.x..r.x + r.w).contains(&p.x) && (r.y..r.y + r.h).contains(&p.y)
        })
    }

    // Aim first at the closest usable part of the common edge of two screens.
    pub fn waypoint(&self, from: Point, goal: Point) -> Point {
        let (Some(start), Some(end)) = (self.screen(from), self.screen(goal)) else {
            return goal;
        };
        if start == end {
            return goal;
        }
        let next = self.first_hop(start, end);
        let (a, b) = (self.0[start].frame, self.0[next].frame);
        let goal = if next == end {
            goal
        } else {
            Point {
                x: b.x + b.w * 0.5,
                y: b.y + b.h * 0.5,
            }
        };
        let cross = |start: f32, end: f32, edge: f32, low: f32, high: f32, u: f32, v: f32| {
            let at = u + (v - u) * ((edge - start) / (end - start));
            if low < high && (at < low || at >= high) {
                if (low..high).contains(&u) {
                    // Already alongside the opening. Cross it squarely.
                    return Some((
                        if end > start {
                            edge
                        } else {
                            edge - min(0.01, edge - end)
                        },
                        u,
                    ));
                }
                let pad = min(0.05, (high - low) * 0.25);
                Some((
                    if end > start {
                        edge - min(0.01, edge - start)
                    } else {
                        edge
                    },
                    max(low + pad, min(at, high - pad)),
                ))
            } else {
                None
            }
        };
        if a.x + a.w == b.x || b.x + b.w == a.x {
            if let Some((x, y)) = cross(
                from.x,
                goal.x,
                max(a.x, b.x),
                max(a.y, b.y),
                min(a.y + a.h, b.y + b.h),
                from.y,
                goal.y,
            ) {
                return Point { x, y };
            }
        } else if (a.y + a.h == b.y || b.y + b.h == a.y)
            && let Some((y, x)) = cross(
                from.y,
                goal.y,
                max(a.y, b.y),
                max(a.x, b.x),
                min(a.x + a.w, b.x + b.w),
                from.x,
                goal.x,
            )
        {
            return Point { x, y };
        }
        goal
    }
}

fn scale(value: f32) -> f32 {
    if (0.01..=100.).contains(&value) {
        value
    } else {
        1.0
    }
}
