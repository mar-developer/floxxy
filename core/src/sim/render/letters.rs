//! Three little ink strokes travel with a sleeper's breath, in the
//! transparent space already reserved for its wings.
use super::{FINISH, Place, Point};
use crate::Rig;
use crate::maths::{clamp, ease, max, min, sqrt};
use crate::sim::tuning::{BREATH_FRAMES, FLOCK, LETTERS_PER_BREATH};
use crate::sim::{Rect, desktop::Desktop};

// One letter every 18 frames. Even counts close the big/small loop.
const INTERVAL: u8 = BREATH_FRAMES / LETTERS_PER_BREATH;
const _: () = assert!(
    LETTERS_PER_BREATH.is_multiple_of(2) && BREATH_FRAMES.is_multiple_of(LETTERS_PER_BREATH)
);
const FADE_IN: f32 = 0.12;
const FADE_OUT: f32 = 0.18;
const SMALL: f32 = 0.16;
const BIG: f32 = 0.26;
const MIN_SMALL: f32 = 5.25;
const MIN_BIG: f32 = 8.;
const GROW: f32 = 0.1;
const RISE: f32 = 0.84;
const DRIFT: f32 = 0.45;
const MIN_DRIFT: f32 = 29.;
const MIN_SIDE_RISE: f32 = 36.;
const OUTWARD: f32 = 0.20;
// Reserve the tucked face at every heading, including the beak.
// The wider box keeps the other bird's trail clear of the tail and crest.
const FACE: [f32; 3] = [0.50, 0.96, 0.18];
const BODY: [f32; 3] = [0.76, 1.09, 0.30];
const PATH_COUNT: usize = 10;
const NEST_BODY: [f32; 3] = [0.61, 0.96, 0.22];
const TUCKED_CHICK: [f32; 3] = [0.55, 0.96, 0.20];
const MIN_TRAVEL: f32 = 0.25;
// The brush centreline, in letter heights, from the cap to the foot.
const STROKE: [(f32, f32); 6] = [
    (-0.35, -0.26),
    (-0.08, -0.37),
    (0.23, -0.41),
    (-0.26, 0.40),
    (0.08, 0.38),
    (0.36, 0.25),
];
const RADIUS: f32 = 0.105;

fn height(big: bool, size: f32) -> f32 {
    if big {
        max(MIN_BIG, BIG * size)
    } else {
        max(MIN_SMALL, SMALL * size)
    }
}

// Project the rounded stroke onto the line of travel. Leave room for
// the longer tip on either neighbour as the two sizes alternate.
fn spacing(travel: Point, big: f32, small: f32) -> f32 {
    let length = travel.length();
    let mut front = 0.;
    let mut back = 0.;
    for (x, y) in STROKE {
        let d = (travel.x * x + travel.y * y) / length;
        front = max(front, d);
        back = max(back, -d);
    }
    (max(front, back) + RADIUS) * big + (min(front, back) + RADIUS) * small + 2. * FINISH.line().0
}

fn capacity(travel: Point, size: f32) -> u8 {
    let length = travel.length();
    let step = spacing(travel, height(true, size), height(false, size));
    if length >= 3. * step {
        3
    } else if length >= 2. * step {
        2
    } else {
        1
    }
}

type Sleeper = (Place, f32);

#[derive(Clone, Copy)]
struct Path {
    trail: Trail,
    cost: u32,
}

fn occupied((place, size): Sleeper, [width, above, below]: [f32; 3]) -> Rect {
    let h = size * place.units;
    let line = (FINISH.line().0 + 1.) * place.units;
    Rect {
        x: place.position.x - width * h - line,
        y: place.position.y - above * h - line,
        w: 2. * (width * h + line),
        h: (above + below) * h + 2. * line,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::sim) struct Trail {
    start: Point,
    end: Point,
    size: f32,
    count: u8,
    bounds: Rect,
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::sim) struct Letter {
    centre: Point,
    pub(super) age: u8,
    pub(super) big: bool,
    life: u8,
}

#[derive(Default, Clone, Copy)]
pub(in crate::sim) struct Stream {
    birth: Option<u8>,
    offset: Option<u8>,
    trails: [Option<Trail>; 3],
}

impl Stream {
    pub fn crosses(&self, rect: Rect) -> bool {
        self.trails
            .iter()
            .flatten()
            .any(|p| overlap(p.bounds, rect))
    }

    // Enter on the next free beat in the hen's clock. Once started,
    // even a late tick or a change of path cannot rephase the stream.
    pub fn stagger(
        &mut self,
        clock: u8,
        index: usize,
        tick: Option<u8>,
        trail: Option<Trail>,
    ) -> Option<Letters> {
        // Let letters already rising over the only chick finish on
        // its original clock before joining the staggered family beat.
        if tick.is_none() || self.offset.is_none() && self.trails.iter().any(Option::is_some) {
            return self.sample(tick, None);
        }
        let phase = (clock + BREATH_FRAMES - INTERVAL * index as u8 / FLOCK as u8) % BREATH_FRAMES;
        if self.offset.is_none() && phase % INTERVAL >= 3 {
            return None;
        }
        let origin = *self.offset.get_or_insert(phase / INTERVAL * INTERVAL);
        self.sample(
            Some((phase + BREATH_FRAMES - origin) % BREATH_FRAMES),
            trail,
        )
    }

    // Steps are at most 100 ms apart, so at most one new letter is due.
    // Older letters finish their own paths when the hatchling moves.
    pub fn sample(&mut self, tick: Option<u8>, trail: Option<Trail>) -> Option<Letters> {
        let Some(tick) = tick else {
            *self = Self::default();
            return None;
        };
        let birth = tick / INTERVAL;
        if self.birth != Some(birth) {
            self.birth = Some(birth);
            self.trails.rotate_right(1);
            self.trails[0] = trail;
        }
        let letters = std::array::from_fn(|i| {
            let path = self.trails[i]?;
            let age = tick % INTERVAL + i as u8 * INTERVAL;
            let life = path.count * INTERVAL;
            if age >= life {
                self.trails[i] = None;
                return None;
            }
            let t = f32::from(age) / f32::from(life);
            let big = (birth as usize + i).is_multiple_of(2);
            Some(Letter {
                centre: path.start.offset(path.end.minus(path.start), t),
                age,
                big,
                life,
            })
        });
        letters.iter().any(Option::is_some).then_some(letters)
    }
}

pub(super) type Letters = [Option<Letter>; 3];

fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

impl Trail {
    // During a path change both letters move on straight lines. Check
    // their closest approach over the time both would be visible.
    fn can_follow(self, old: Self, age: u8) -> bool {
        if age >= old.count || self == old || !overlap(self.bounds, old.bounds) {
            return true;
        }
        let duration = self.count.min(old.count - age);
        let at = |path: Self, t| {
            path.start.offset(
                path.end.minus(path.start),
                f32::from(t) / f32::from(path.count),
            )
        };
        let start = self.start.minus(at(old, age));
        let end = at(self, duration).minus(at(old, age + duration));
        let v = end.minus(start);
        let dot = |a: Point| a.x * v.x + a.y * v.y;
        let delta = start.offset(v, clamp(-dot(start) / max(dot(v), 1e-6), 0., 1.));
        let big = height(true, self.size);
        // Two births apart the letters may both be big.
        let small = height(age == 2, self.size);
        delta.length() > 0. && delta.length() >= spacing(delta, big, small)
    }

    pub fn side_room(desktop: &Desktop, place: Place, size: f32, index: usize, left: bool) -> i8 {
        if index == 1 {
            return if left { -1 } else { 1 };
        }
        if index == 0
            && let Some(i) = desktop.screen(place.position)
        {
            let r = desktop.0[i].frame;
            let span = size * place.units;
            if place.position.y - r.y < 2.2 * span || r.y + r.h - place.position.y < 2.2 * span {
                if place.position.x - r.x < 1.9 * span {
                    return 1;
                }
                if r.x + r.w - place.position.x < 1.9 * span {
                    return -1;
                }
            }
        }
        0
    }

    // Reserve space for the hen before placing an egg or another chick.
    pub fn reserve(
        desktop: &Desktop,
        feet: Point,
        size: f32,
        chick: f32,
        elder: Option<Point>,
    ) -> Option<Self> {
        let place = desktop.place(feet);
        let bird = (place, size);
        Self::paths(desktop, bird, elder.map(|p| p.x > feet.x), Some(0))
            .into_iter()
            .flatten()
            .filter(|p| {
                !overlap(p.trail.bounds, occupied(bird, NEST_BODY))
                    && elder.is_none_or(|e| !p.trail.blocked(place, chick).contains(e))
            })
            .min_by_key(|p| p.cost)
            .map(|p| p.trail)
    }

    pub fn crosses(self, area: Rect) -> bool {
        overlap(self.bounds, area)
    }

    // Expand the path by the chick's painted bounds and a small
    // allowance for the last fraction of a step to its destination.
    pub fn blocked(self, place: Place, chick: f32) -> Rect {
        let body = occupied(
            (
                Place {
                    position: Point::default(),
                    ..place
                },
                chick,
            ),
            TUCKED_CHICK,
        );
        let b = self.bounds;
        Rect {
            x: b.x - body.x - body.w - 0.2,
            y: b.y - body.y - body.h - 0.2,
            w: b.w + body.w + 0.4,
            h: b.h + body.h + 0.4,
        }
    }

    pub fn family(
        desktop: &Desktop,
        birds: &[Sleeper],
        streams: &mut [Stream; FLOCK],
        egg: Option<Rect>,
    ) -> [Option<Self>; FLOCK] {
        let mut chosen = [None; FLOCK];
        if birds.len() <= 2 && egg.is_none() {
            chosen[..2].copy_from_slice(&Self::layout(
                desktop,
                birds[0],
                birds.get(1).copied(),
                &mut streams[..2],
            ));
            return chosen;
        }
        let mut order = std::array::from_fn::<_, FLOCK, _>(|i| i);
        let origin = birds[0].0.position;
        order[1..birds.len()].sort_by(|&a, &b| {
            birds[a]
                .0
                .position
                .minus(origin)
                .length()
                .total_cmp(&birds[b].0.position.minus(origin).length())
        });
        let split = birds[1..].iter().any(|b| b.0.position.x < origin.x)
            && birds[1..].iter().any(|b| b.0.position.x >= origin.x);
        for &i in &order[..birds.len()] {
            let bird = birds[i];
            let paths = Self::paths(
                desktop,
                bird,
                Some(if i == 0 {
                    birds[1].0.position.x > origin.x
                } else {
                    bird.0.position.x < origin.x
                }),
                Some(i),
            );
            for old in &mut streams[i].trails {
                if old.is_some()
                    && !paths.iter().flatten().any(|p| Some(p.trail) == *old)
                    && !Self::paths(desktop, bird, None, None)
                        .iter()
                        .flatten()
                        .any(|p| Some(p.trail) == *old)
                {
                    *old = None;
                }
            }
            chosen[i] = paths
                .iter()
                .flatten()
                .filter(|path| {
                    let t = path.trail;
                    egg.is_none_or(|e| !overlap(t.bounds, e))
                        && birds.iter().enumerate().all(|(j, &other)| {
                            !overlap(
                                t.bounds,
                                occupied(other, if j == 0 { NEST_BODY } else { TUCKED_CHICK }),
                            ) && chosen[j].is_none_or(|p: Trail| !overlap(t.bounds, p.bounds))
                        })
                })
                // When both flanks are occupied, rise over the crown
                // to leave clear columns above the chicks.
                .min_by_key(|p| {
                    (
                        i == 0 && split && p.trail.end.x.abs() > 0.51 * bird.1,
                        p.cost,
                    )
                })
                .map(|p| p.trail);
        }
        // Reserve the best paths first, then let conflicting letters
        // finish. Otherwise a busy trail can block its replacement forever.
        for (i, path) in chosen.iter_mut().enumerate().take(birds.len()) {
            if path.is_some_and(|p| {
                streams.iter().enumerate().any(|(j, s)| {
                    if j == i {
                        s.trails.iter().enumerate().any(|(age, old)| {
                            old.is_some_and(|old| !p.can_follow(old, age as u8 + 1))
                        })
                    } else {
                        s.crosses(p.bounds)
                    }
                })
            }) {
                *path = None;
            }
        }
        chosen
    }

    fn layout(
        desktop: &Desktop,
        bird: Sleeper,
        chick: Option<Sleeper>,
        streams: &mut [Stream],
    ) -> [Option<Self>; 2] {
        let away = chick.map(|(p, _)| p.position.x > bird.0.position.x);
        let first = Self::paths(desktop, bird, away, None);
        let second = chick.map_or([None; PATH_COUNT], |other| {
            Self::paths(desktop, other, away.map(|side| !side), None)
        });
        // Only a screen or size change can invalidate an old path.
        for (stream, paths) in streams.iter_mut().zip([&first, &second]) {
            for old in &mut stream.trails {
                if old.is_some() && !paths.iter().flatten().any(|p| Some(p.trail) == *old) {
                    *old = None;
                }
            }
        }
        // At the next birth the youngest existing letter is one interval old.
        let clear = |trail: Trail, stream: &Stream| {
            stream
                .trails
                .iter()
                .enumerate()
                .all(|(i, old)| old.is_none_or(|old| trail.can_follow(old, i as u8 + 1)))
        };
        let first = first.iter().flatten().filter(|a| {
            chick.is_none_or(|other| !overlap(a.trail.bounds, occupied(other, BODY)))
                && clear(a.trail, &streams[0])
        });
        let second = second.iter().flatten().filter(|b| {
            !overlap(b.trail.bounds, occupied(bird, BODY)) && clear(b.trail, &streams[1])
        });
        // Prefer two clear trails, then the hen's alone, then the chick's.
        // Never trade clearance for a shorter or more convenient path.
        let mut paths = [None, None];
        let mut best = (true, u32::MAX);
        for a in first {
            let b = second
                .clone()
                .filter(|b| !overlap(a.trail.bounds, b.trail.bounds))
                .min_by_key(|b| b.cost);
            let cost = (b.is_none(), a.cost + b.map_or(0, |p| p.cost));
            if cost < best {
                best = cost;
                paths = [Some(a.trail), b.map(|p| p.trail)];
            }
        }
        if paths[0].is_none() {
            paths[1] = second.min_by_key(|b| b.cost).map(|b| b.trail);
        }
        // Wait to start a conflicting path until the other bird's
        // last old letter has passed. Do not redirect a letter in flight.
        for (new, other) in paths.iter_mut().zip(streams.iter().rev()) {
            if let Some(path) = new
                && other
                    .trails
                    .iter()
                    .flatten()
                    .any(|old| overlap(path.bounds, old.bounds))
            {
                *new = None;
            }
        }
        paths
    }

    fn paths(
        desktop: &Desktop,
        (place, size): (Place, f32),
        prefer_left: Option<bool>,
        family: Option<usize>,
    ) -> [Option<Path>; PATH_COUNT] {
        let feet = place.position;
        let extra = family.map_or(0., |i| {
            Self::side_room(desktop, place, size, i, prefer_left.unwrap_or(false)) as f32
                * super::SIDE_ROOM
        });
        let mut left = size * (super::MARGIN_BOX * 0.5 - extra);
        let mut right = size * (super::MARGIN_BOX * 0.5 + extra);
        let anchor = if family.is_some_and(|i| i > 0) {
            super::NEST_GROUND
        } else {
            super::GROUND
        };
        let mut above = size * super::MARGIN_BOX * anchor;
        let mut below = size * super::MARGIN_BOX * (1. - anchor);
        if let Some(index) = desktop.screen(feet) {
            let r = desktop.0[index].frame;
            left = min(left, (feet.x - r.x) / place.units);
            right = min(right, (r.x + r.w - feet.x) / place.units);
            above = min(above, (feet.y - r.y) / place.units);
            below = min(below, (r.y + r.h - feet.y) / place.units);
        }
        // Leave the keyline and a pixel for the app's window rounding.
        let pad = height(true, size) * 0.53 + FINISH.line().0 + 1.;
        if left + right <= 2. * pad || above + below <= 2. * pad {
            return [None; PATH_COUNT];
        }
        // A lone sleeper starts towards the roomier side at an edge.
        let side = if prefer_left.unwrap_or(left > right) {
            -1.
        } else {
            1.
        };
        let clear = (pad + FINISH.line().0 + 1.25) / size;
        let high = FACE[1] + clear;
        let low = BODY[2] + clear;
        let across = BODY[0] + clear;
        // Try above the head, alongside it, and finally in the space
        // below the feet. Near an edge keep only the clear part of a path.
        // The ink stops shrinking on Small chicks. Keep enough drift above
        // and below them, and enough rise for the paths beside them.
        let span = MIN_DRIFT / size;
        let room = super::MARGIN_BOX * 0.5 - pad / size;
        let start = |offset| clamp(room - span, 0., offset);
        let rise = max(0.86, MIN_SIDE_RISE / size);
        let mut options = [
            [
                start(OUTWARD),
                -high,
                OUTWARD + max(DRIFT, span),
                -high - RISE,
            ],
            [across, -0.40, 1.22, -0.40 - rise],
            [across, 0.34, 1.22, 0.34 - rise],
            [start(0.13), low, max(1.16, 0.13 + span), low],
            [0.68, low, 1.28, low],
        ];
        if let Some(index) = family {
            if index > 0 {
                // Stay above this chick. The eldest may have fallen
                // asleep directly below the hen and need a side path.
                let x = 0.05;
                let y = TUCKED_CHICK[1] + clear + 0.04;
                options[0] = [x, -y, x + 0.045, -y - 1.2];
                options[3] = [x, -y, x, -y - 1.2];
                options[4] = [x, -y, x + 0.55, -y - 1.2];
                if index == 1 {
                    options[2] = [1.49, -0.35, 1.52, -1.65];
                    options[1] = [0.86, -0.42, 0.9, -1.76];
                }
            } else {
                let high = high + 0.15;
                options[3] = [0.08, -high, 0.08, -high - RISE];
                options[1] = [0.50, -high, 0.50, -high - RISE];
                // At a corner, rise beside the head in the last clear
                // column, even when a chick is tucked below that side.
                let edge = room + extra.abs();
                options[4] = [edge, 0.34, edge, -1.];
            }
            options.swap(1, 3);
            options.swap(2, 4);
        }
        std::array::from_fn(|i| {
            let [x, y, end_x, end_y] = options[i / 2];
            let direction = if i % 2 == 0 { side } else { -side };
            let point = |x: f32, y: f32| Point {
                x: clamp(x * size * direction, -left + pad, right - pad),
                y: clamp(y * size, -above + pad, below - pad),
            };
            let start = point(x, y);
            let end = point(end_x, end_y);
            let travel = end.minus(start);
            if family.is_some() && (-travel.y < 0.12 * size || -travel.y < travel.x.abs() * 0.6) {
                return None;
            }
            if (family.is_none() && travel.length() < MIN_TRAVEL * size) || end.x * direction <= 0.
            {
                return None;
            }
            // Either end can carry a big letter.
            let x = min(start.x, end.x) - pad;
            let y = end.y - pad;
            let bounds = Rect {
                x: feet.x + x * place.units,
                y: feet.y + y * place.units,
                w: (max(start.x, end.x) + pad - x) * place.units,
                h: (start.y + pad - y) * place.units,
            };
            let bird = (place, size);
            if family.is_none() && overlap(bounds, occupied(bird, FACE)) {
                return None;
            }
            let count = capacity(travel, size);
            let cost = i as u32
                + u32::from(family.is_some() && i >= 4) * 32
                + u32::from(3 - count) * (PATH_COUNT as u32 + 1)
                + u32::from(overlap(bounds, occupied(bird, BODY)));
            Some(Path {
                trail: Self {
                    start,
                    end,
                    size,
                    count,
                    bounds,
                },
                cost,
            })
        })
    }
}

// Save only painted runs. A dense screen can put thousands of
// identical pixels in the flat ink and edge of one large letter.
pub(super) struct Span {
    start: u32,
    end: u32,
    colour: [u8; 4],
}

impl Span {
    pub fn paint(&self, pixels: &mut [u8]) {
        let keep = 255 - u16::from(self.colour[3]);
        for dst in pixels[self.start as usize..self.end as usize]
            .as_chunks_mut::<4>()
            .0
        {
            if dst[3] == 0 {
                *dst = self.colour;
            } else {
                for (c, src) in dst.iter_mut().zip(self.colour) {
                    *c = src + ((u16::from(*c) * keep + 127) / 255) as u8;
                }
            }
        }
    }
}

impl Letter {
    #[cfg(test)]
    pub(super) fn assert_continues(self, next: Option<Letters>, height: f32) {
        // The hatch replay advances three frames at once.
        // Track the actual stroke through births, including across tick zero.
        let age = self.age + 3;
        if age < self.life {
            let next = next
                .into_iter()
                .flatten()
                .flatten()
                .find(|z| z.age == age && z.big == self.big)
                .expect("visible letter disappeared");
            assert_eq!(next.life, self.life);
            assert!(
                next.centre.minus(self.centre).length() < 0.13 * height,
                "letter jumped from {:?} to {:?}",
                self.centre,
                next.centre
            );
        }
    }

    fn opacity(self) -> f32 {
        let t = f32::from(self.age) / f32::from(self.life);
        ease(t / FADE_IN) * ease((1. - t) / FADE_OUT)
    }

    fn height(self, size: f32) -> f32 {
        let h = height(self.big, size);
        let t = f32::from(self.age) / f32::from(self.life);
        h * (1. - GROW * (1. - ease(t / FADE_IN)))
    }

    pub(super) fn raster(
        self,
        side: u32,
        origin: [i32; 2],
        density: f32,
        size: f32,
        rig: &Rig,
        bgra: bool,
    ) -> Box<[Span]> {
        let ink = rig.chicken().colours.eye.0;
        let (line, edge) = FINISH.line();
        let mut spans = Vec::<Span>::new();
        let opacity = self.opacity();
        let height = self.height(size) * density;
        let cx = origin[0] as f32 + density * self.centre.x;
        let cy = origin[1] as f32 + density * self.centre.y;
        let radius = height * 0.69 + line * density + 1.;
        let bounds = |v: f32| {
            ((v - radius) as usize).max(1)..((v + radius) as usize + 1).min(side as usize - 1)
        };
        let stride = side as usize * 4;
        for y in bounds(cy) {
            for x in bounds(cx) {
                let u = (x as f32 + 0.5 - cx) / height;
                let v = (y as f32 + 0.5 - cy) / height;
                let distance = letter(u, v) * height;
                let outer = clamp(0.5 + line * density - distance, 0., 1.);
                if outer == 0. {
                    continue;
                }
                let fill = clamp(0.5 - distance, 0., 1.);
                let i = (y * stride + x * 4) as u32;
                let mut pixel = [0; 4];
                for c in 0..3 {
                    let colour = fill * ink[c] as f32 + (outer - fill) * edge[c] * 255.;
                    pixel[c] = (colour * opacity + 0.5) as u8;
                }
                pixel[3] = (outer * opacity * 255. + 0.5) as u8;
                if bgra {
                    pixel.swap(0, 2);
                }
                if pixel[3] > 0 {
                    if let Some(last) = spans.last_mut()
                        && last.end == i
                        && last.colour == pixel
                    {
                        last.end += 4;
                    } else {
                        spans.push(Span {
                            start: i,
                            end: i + 4,
                            colour: pixel,
                        });
                    }
                }
            }
        }
        spans.into_boxed_slice()
    }
}

// A slightly tipped brush stroke with round ends and a rising foot.
fn letter(x: f32, y: f32) -> f32 {
    let stroke = |i: usize| {
        let (a, b) = STROKE[i];
        let (c, d) = STROKE[i + 1];
        let (u, v) = (c - a, d - b);
        let (x, y) = (x - a, y - b);
        let t = clamp((x * u + y * v) / (u * u + v * v), 0., 1.);
        let (x, y) = (x - t * u, y - t * v);
        x * x + y * y
    };
    let cap = min(stroke(0), stroke(1));
    let foot = min(stroke(3), stroke(4));
    sqrt(min(cap, min(stroke(2), foot))) - RADIUS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Screen;
    use crate::sim::tuning::{LARGE, MEDIUM, SMALL, TUCK};

    #[test]
    fn a_stream_builds_from_one_letter_then_alternates_across_breaths() {
        let desktop = Desktop(&[]);
        for size in [SMALL * 0.62, MEDIUM, LARGE * 1.32] {
            let mut stream = Stream::default();
            let path = Trail::layout(
                &desktop,
                (desktop.place(Point::default()), size),
                None,
                &mut [Stream::default(); 2],
            )[0];
            let mut previous = Vec::new();
            for breath in 0..3 {
                for tick in 0..BREATH_FRAMES {
                    let letters = stream.sample(Some(tick), path).unwrap();
                    let birth = tick / INTERVAL;
                    let count = if breath == 0 { 3.min(birth + 1) } else { 3 };
                    assert_eq!(letters.iter().flatten().count(), count as usize);
                    if count == 3 {
                        let [a, b, c] = letters.map(Option::unwrap);
                        assert!(a.opacity() + b.opacity() + c.opacity() >= 1.99);
                        if birth.is_multiple_of(2) {
                            assert!(
                                a.height(size) > b.height(size) * 1.3
                                    && c.height(size) > b.height(size) * 1.3
                            );
                        } else {
                            assert!(
                                b.height(size) > a.height(size) * 1.3
                                    && b.height(size) > c.height(size) * 1.3
                            );
                        }
                    }
                    if breath == 1 {
                        previous.push(letters);
                    }
                    if breath == 2 {
                        assert!(previous[tick as usize] == letters);
                    }
                }
            }
            assert!(stream.sample(None, path).is_none());
            assert_eq!(
                stream
                    .sample(Some(0), path)
                    .unwrap()
                    .iter()
                    .flatten()
                    .count(),
                1
            );
        }
    }

    // Measure the ink itself, independently of the projection used to lay it out.
    // The nearest pair of points on two disjoint polylines includes a vertex.
    fn ink_gap(a: Letter, b: Letter, size: f32) -> f32 {
        let from = |a: Letter, b: Letter| {
            let ha = a.height(size);
            let hb = b.height(size);
            let d = a.centre.minus(b.centre);
            STROKE.into_iter().fold(f32::INFINITY, |gap, (x, y)| {
                let distance = letter((d.x + x * ha) / hb, (d.y + y * ha) / hb);
                min(gap, distance * hb - RADIUS * ha)
            })
        };
        min(from(a, b), from(b, a))
    }

    #[test]
    fn the_hen_has_a_rising_path_in_every_corner_with_her_family() {
        use crate::{Body, Config, Input, Sim, Size};
        let screen = Screen {
            frame: Rect {
                x: -800.,
                y: -600.,
                w: 1600.,
                h: 1200.,
            },
            units_per_point: 1.,
            pixels_per_unit: 0.,
        };
        for hen in Sim::catalog().iter().filter(|c| c.body == Body::Hen) {
            for size in [Size::Small, Size::Medium, Size::Large] {
                for (x, y) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    for d in [8., 30., 60.] {
                        let mut sim = Sim::new(Config::default());
                        sim.set_chicken(hen.id);
                        sim.set_size(size);
                        sim.set_quick_rest(true);
                        for i in 0..900 {
                            let pointer = if i < 10 {
                                Point::default()
                            } else {
                                Point {
                                    x: x * (800. - d),
                                    y: y * (600. - d),
                                }
                            };
                            sim.step(&Input {
                                dt: 0.1,
                                screens: &[screen],
                                pointer,
                                ..Default::default()
                            });
                            if let Some(egg) = &sim.egg
                                && egg.age < egg.hatch
                                && !sim.hatchlings.is_empty()
                            {
                                let bounds = egg.bounds(
                                    crate::sim::tuning::points(size)
                                        * crate::sim::catalog::rig(hen.id).height(),
                                );
                                assert!(!sim.streams.iter().any(|s| s.crosses(bounds)));
                            }
                            if matches!(i, 589 | 699 | 789 | 899) {
                                let path = sim.streams[0].trails[0]
                                    .unwrap_or_else(|| panic!("{hen:?} {size:?} {x} {y} {d} {i}"));
                                assert!(path.end.y < path.start.y);
                                for other in &sim.streams[1..] {
                                    for p in other.trails.iter().flatten() {
                                        assert!(!overlap(path.bounds, p.bounds));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn four_sleepers_take_turns_above_their_heads_in_open_space() {
        use crate::{Body, Config, Input, Sim, Size};
        let screen = Screen {
            frame: Rect {
                x: -800.,
                y: -600.,
                w: 1600.,
                h: 1200.,
            },
            units_per_point: 1.,
            pixels_per_unit: 0.,
        };
        for hen in Sim::catalog().iter().filter(|c| c.body == Body::Hen) {
            for size in [Size::Small, Size::Medium, Size::Large] {
                for direction in [-1., 1.] {
                    let mut sim = Sim::new(Config::default());
                    sim.set_chicken(hen.id);
                    sim.set_size(size);
                    sim.set_quick_rest(true);
                    let mut input = Input {
                        dt: 0.1,
                        screens: &[screen],
                        ..Default::default()
                    };
                    for i in 0..900 {
                        input.pointer.x = if i == 0 { direction * 240. } else { 0. };
                        sim.step(&input);
                        if let Some(egg) = &sim.egg
                            && egg.age < egg.hatch
                            && !sim.hatchlings.is_empty()
                        {
                            for bird in sim.animations() {
                                assert!(
                                    bird.position.minus(egg.position()).length()
                                        > 0.45 * crate::sim::tuning::points(size)
                                );
                            }
                        }
                    }
                    assert_eq!(sim.animations().len(), 4);
                    input.dt = 1. / 30.;
                    let mut births = [0; FLOCK];
                    let mut last = [None; FLOCK];
                    for tick in 0..BREATH_FRAMES {
                        let before = sim.streams;
                        assert_eq!(sim.step(&input).next_in, input.dt);
                        let mut due = 0;
                        for (i, stream) in sim.streams.iter().enumerate() {
                            let path = stream.trails[0].expect("each sleeper needs a stream");
                            assert!(path.start.y > path.end.y && path.start.y < 0.);
                            for neighbor in &sim.streams[..i] {
                                assert!(!overlap(path.bounds, neighbor.trails[0].unwrap().bounds));
                            }
                            if stream.birth != before[i].birth {
                                due += 1;
                                if let Some(t) = last[i] {
                                    assert_eq!(tick - t, INTERVAL);
                                }
                                last[i] = Some(tick);
                                births[i] += 1;
                            }
                        }
                        assert!(due <= 1);
                    }
                    assert_eq!(births, [LETTERS_PER_BREATH; FLOCK]);
                }
            }
        }
    }

    #[test]
    fn every_chicken_and_hatchling_leaves_room_for_both_light_edges() {
        use crate::{Config, Input, Sim, Size};
        let screen = Screen {
            frame: Rect {
                x: -500.,
                y: -500.,
                w: 1000.,
                h: 1000.,
            },
            units_per_point: 1.,
            pixels_per_unit: 0., // Only the paths and the stroke geometry are needed.
        };
        let mut shortest = f32::INFINITY;
        let mut seen = [false; 4];
        for info in Sim::catalog() {
            for size in [Size::Small, Size::Medium, Size::Large] {
                for (x, y) in [
                    (0., 0.),
                    (0., -480.),
                    (-498., -498.),
                    (498., -498.),
                    (-498., 498.),
                    (498., 498.),
                ] {
                    let mut sim = Sim::new(Config::default());
                    sim.set_chicken(info.id);
                    sim.set_size(size);
                    sim.set_quick_rest(true);
                    for step in 1..=480 {
                        sim.step(&Input {
                            pointer: if step == 1 {
                                Point { x: 250., y: 0. }
                            } else {
                                Point { x, y }
                            },
                            dt: 0.1,
                            screens: &[screen],
                            ..Input::default()
                        });
                        // Alone, then again with the hatchling tucked in.
                        if step != 270 && !(step == 480 && !sim.hatchlings.is_empty()) {
                            continue;
                        }
                        for stream in sim.streams {
                            let Some(path) = stream.trails[0] else {
                                continue;
                            };
                            let mut replay = stream;
                            for tick in 0..BREATH_FRAMES {
                                let letters = replay.sample(Some(tick), Some(path)).unwrap();
                                let count = letters.iter().flatten().count();
                                assert_eq!(count, path.count as usize);
                                seen[count] = true;
                                for pair in letters.windows(2) {
                                    if let [Some(a), Some(b)] = pair {
                                        assert_ne!(a.big, b.big);
                                        shortest = min(shortest, ink_gap(*a, *b, path.size));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(seen[1] && seen[2] && seen[3]);
        assert!(shortest >= 2. * FINISH.line().0, "{shortest} pt");
    }

    #[test]
    fn changing_capacity_keeps_each_letter_on_its_original_path() {
        let mut stream = Stream::default();
        let mut previous = [None; 3];
        let size = 24.;
        for tick in (0..BREATH_FRAMES).step_by(3) {
            let dx = [30., 30., -20., -20., 10., -30.][(tick / INTERVAL) as usize];
            let end = Point { x: dx, y: 0. };
            let path = Trail {
                start: Point::default(),
                end,
                count: capacity(end, size),
                size,
                bounds: Rect {
                    x: -38.,
                    y: -8.,
                    w: 76.,
                    h: 16.,
                },
            };
            assert_eq!(path.count, (dx.abs() / 10.) as u8);
            let next = stream.sample(Some(tick), Some(path)).unwrap();
            for letter in previous.into_iter().flatten() {
                Letter::assert_continues(letter, Some(next), size);
            }
            previous = next;
        }
    }

    #[test]
    fn an_older_letter_can_block_the_start_of_a_new_side_path() {
        let desktop = Desktop(&[]);
        let bird = (desktop.place(Point::default()), SMALL);
        let paths = Trail::paths(&desktop, bird, None, None);
        let upper = paths[2].unwrap().trail;
        let lower = paths[4].unwrap().trail;
        assert!(upper.can_follow(lower, 1));
        assert!(!upper.can_follow(lower, 2));
        assert!(upper.can_follow(lower, 3));
    }

    #[test]
    fn paired_trails_clear_both_sleepers_and_each_other_at_all_four_corners() {
        let frame = Rect {
            x: -800.,
            y: -120.,
            w: 800.,
            h: 600.,
        };
        let desktop = Desktop(&[Screen {
            frame,
            units_per_point: 1.25,
            pixels_per_unit: 1.,
        }]);
        for size in [SMALL, MEDIUM, LARGE] {
            for x in [-800., -752., -400., -48., -1.] {
                for y in [-120., -94., -44., 150., 406., 455., 479.] {
                    let hen = desktop.place(Point { x, y });
                    for angle in 0..24 {
                        let axis = Point::heading(std::f32::consts::TAU * angle as f32 / 24.);
                        let spot = hen.position.offset(axis, size * hen.units * TUCK);
                        let chick = desktop.place(spot);
                        if chick.position != spot {
                            continue;
                        }
                        let first = (hen, size);
                        let second = (chick, size * 0.62);
                        let [a, b] = Trail::layout(
                            &desktop,
                            first,
                            Some(second),
                            &mut [Stream::default(); 2],
                        );
                        let bounds = |bird, other, trail: Trail| {
                            let r = trail.bounds;
                            assert!(r.x >= frame.x - 0.001 && r.y >= frame.y - 0.001);
                            assert!(r.x + r.w <= 0.001 && r.y + r.h <= 480.001);
                            assert!(!overlap(r, occupied(bird, FACE)));
                            assert!(!overlap(r, occupied(other, BODY)));
                            r
                        };
                        let ra = a.map(|letter| bounds(first, second, letter));
                        let rb = b.map(|letter| bounds(second, first, letter));
                        assert!(ra.is_some() || rb.is_some(), "{size} {x} {y} {angle}");
                        if let (Some(a), Some(b)) = (ra, rb) {
                            assert!(!overlap(a, b));
                        }
                    }
                }
            }
        }
    }
}
