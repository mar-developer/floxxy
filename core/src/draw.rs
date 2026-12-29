//! Fills a posed chicken with flat colour, into a small block of pixels.
//!
//! With no perspective, a volume seen from any side has an outline that can be
//! written down exactly: a circle swept along a line, squashed if the volume is
//! pressed thin. So there are no triangles here. For each pixel the drawing
//! works out how far it is from the outline of each part, which gives clean
//! smooth edges at any size, and how near the front of each part is, which says
//! what hides what. Where two parts meet inside a pixel, that pixel alone is
//! looked at more closely.

use crate::chickens::{Colour, Colours};
use crate::maths::{Vec3, blend_min, clamp, max, min, mix, sqrt};
use crate::view::{TILT_SIN, View, seen};
use crate::volume::{Paint, Part, Volume};
use std::ops::Range;

/// How the edge of a chicken is finished, so it shows on any background.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Finish {
    /// No outline: just the flat colours.
    #[default]
    Plain,
    /// A thin light line around the chicken.
    LightKeyline,
    /// A thin dark line around the chicken.
    DarkLine,
}

impl Finish {
    /// Every finish, in the order they are offered.
    pub const ALL: [Self; 3] = [Self::Plain, Self::LightKeyline, Self::DarkLine];

    /// How wide the line is in points, and its colour.
    pub(crate) fn line(self) -> (f32, [f32; 3]) {
        match self {
            Self::Plain => (0.0, [0.0; 3]),
            Self::LightKeyline => (1.4, [0.965; 3]),
            Self::DarkLine => (1.1, [0.13; 3]),
        }
    }
}

/// A finished picture: a small block of pixels, and where it belongs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// Where the top left corner belongs on the desktop, in whole pixels right
    /// and down from the spot that shows the world's origin. Divide by the
    /// view's density for points.
    pub origin: [i32; 2],
    /// Red, green, blue and alpha for each pixel, row by row from the top. The
    /// colours are already multiplied by alpha, which is what both the Mac and
    /// Windows want for a see-through window.
    pub pixels: Vec<u8>,
}

impl Drawing {
    /// Whether there is no picture. Then the width and height are both 0.
    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }

    /// Makes it empty, but keeps its memory.
    pub(crate) fn clear(&mut self) {
        (self.width, self.height, self.origin) = (0, 0, [0, 0]);
        self.pixels.clear();
    }

    /// The pixels with the colours not multiplied by alpha, which is what a
    /// browser canvas and a PNG file want.
    pub fn straight_pixels(&self) -> Vec<u8> {
        let mut pixels = self.pixels.clone();
        for [colour @ .., alpha] in pixels.as_chunks_mut::<4>().0 {
            let alpha = u32::from(*alpha);
            for channel in colour {
                let whole = u32::from(*channel) * 255 + alpha / 2;
                *channel = whole.checked_div(alpha).unwrap_or(0).min(255) as u8;
            }
        }
        pixels
    }
}

/// The most pixels in one picture, which is a square of 2048. The largest hen
/// on the sharpest screen takes well under a quarter of it with her wings open.
const MOST_PIXELS: usize = 1 << 22;
/// The furthest any edge may be from the world's origin, in pixels. Up to here
/// a number still holds the eighth of a pixel that the closest look needs.
const FURTHEST: f32 = (1 << 20) as f32;
/// Pixels along one side of the tiles the picture is worked through in.
const TILE: usize = 8;
/// Pixels in a tile.
const TILE_AREA: usize = TILE * TILE;
/// Looks along one side of a pixel where parts meet.
const LOOKS: usize = 4;
/// Looks in such a pixel.
const PIXEL_LOOKS: usize = LOOKS * LOOKS;
/// Surfaces closer together than this many pixels may cross inside a pixel.
const CLOSE: f32 = 3.0;
/// From the middle of a tile to its corner, and a little over, because the
/// distance to a pressed volume is an estimate.
const TILE_REACH: f32 = 7.5;
/// Darkest the shadow gets, from 0 to 1.
const SHADOW: f32 = 0.2;

/// A volume as the viewer sees it, measured in pixels.
struct Outline {
    x: f32,
    y: f32,
    /// Undoes the squash of a pressed volume. Symmetric, so three numbers.
    squash: Option<[f32; 3]>,
    /// The most that undoing the squash stretches any length.
    stretch: f32,
    /// Direction of the axis after undoing the squash, and its length.
    axis: [f32; 2],
    length: f32,
    from: f32,
    to: f32,
    lean: f32,
    upright: f32,
    /// One end's circle holds the other's, so the outline is that circle.
    single: bool,
    /// How far along the side the first end's circle takes over from it, and
    /// from where on the second end's does.
    first_until: f32,
    second_from: f32,
    /// How near the middle of the first end is, and how that changes across
    /// the picture and along the axis.
    near: f32,
    near_slope: [f32; 2],
    near_along: f32,
    bulge: f32,
    /// Numbers for finding the nearest point of the front, worked out once.
    curve: f32,
    reach: f32,
    /// Where the nearest front can be, if the outline is one end's circle.
    inner: Inner,
    /// How near the second end gets.
    nearest_end: f32,
    bounds: Bounds,
}

/// Which ball along the axis can be the nearest at some point of the picture,
/// for a volume that points so much at the viewer that one end's circle holds
/// the other's.
#[derive(Clone, Copy)]
enum Inner {
    /// Always the ball at this end, 0 or 1: it hides all the others.
    End(f32),
    /// The smaller end sticks out toward the viewer, so it may be any of them.
    /// Holds the length of (`near_along`, `bulge` times the root of `curve`),
    /// where `curve` is negative or next to nothing.
    Between(f32),
}

#[derive(Clone, Copy)]
struct Bounds {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl Bounds {
    const NONE: Self = Self {
        left: f32::MAX,
        top: f32::MAX,
        right: f32::MIN,
        bottom: f32::MIN,
    };

    fn around(self, o: Self) -> Self {
        Self {
            left: min(self.left, o.left),
            top: min(self.top, o.top),
            right: max(self.right, o.right),
            bottom: max(self.bottom, o.bottom),
        }
    }

    fn touches(&self, o: &Self, margin: f32) -> bool {
        self.left - margin <= o.right
            && self.right + margin >= o.left
            && self.top - margin <= o.bottom
            && self.bottom + margin >= o.top
    }
}

impl Outline {
    fn new(volume: &Volume, scale: f32) -> Self {
        let from = seen(volume.from) * scale;
        let to = seen(volume.to) * scale;
        let (from_radius, to_radius) = (volume.from_radius * scale, volume.to_radius * scale);
        let step = to - from;

        let mut squash = None;
        let mut stretch = 1.0;
        let mut near_slope = [0.0, 0.0];
        let mut bulge = 1.0;
        let mut axis = [step.x, step.y];
        if volume.thin < 1.0 {
            let n = seen(volume.flat);
            let k = 1.0 / (volume.thin * volume.thin) - 1.0;
            let front = 1.0 / (1.0 + k * n.z * n.z);
            bulge = sqrt(front);
            near_slope = [-k * n.z * front * n.x, -k * n.z * front * n.y];
            let across = n.x * n.x + n.y * n.y;
            if across > 1e-8 {
                let narrow = sqrt(1.0 - (1.0 - volume.thin * volume.thin) * across);
                let g = (1.0 / narrow - 1.0) / across;
                let m = [1.0 + g * n.x * n.x, g * n.x * n.y, 1.0 + g * n.y * n.y];
                axis = [m[0] * step.x + m[1] * step.y, m[1] * step.x + m[2] * step.y];
                squash = Some(m);
                stretch = 1.0 / narrow;
            }
        }

        let length = sqrt(axis[0] * axis[0] + axis[1] * axis[1]);
        let narrowing = from_radius - to_radius;
        let single = length <= narrowing.abs() + 1e-4;
        let lean = if single { 0.0 } else { narrowing / length };
        let upright = sqrt(1.0 - lean * lean);
        let (first_until, second_from) = if !single {
            (0.0, length * upright)
        } else if from_radius >= to_radius {
            (f32::MAX, f32::MAX)
        } else {
            (f32::MIN, f32::MIN)
        };
        let near_along = step.z - near_slope[0] * step.x - near_slope[1] * step.y;
        let curve = length * length - narrowing * narrowing;
        let reach = if single {
            0.0
        } else {
            near_along / (curve * sqrt(near_along * near_along / curve + bulge * bulge))
        };
        let rise = near_along * near_along + bulge * bulge * curve;
        let inner = if narrowing == 0.0 {
            Inner::End(if near_along > 0.0 { 1.0 } else { 0.0 })
        } else if near_along * narrowing > 0.0 && rise > 1e-6 * near_along * near_along {
            Inner::Between(sqrt(rise))
        } else {
            Inner::End(if narrowing > 0.0 { 0.0 } else { 1.0 })
        };
        Self {
            x: from.x,
            y: from.y,
            squash,
            stretch,
            axis: if length > 1e-6 {
                [axis[0] / length, axis[1] / length]
            } else {
                [1.0, 0.0]
            },
            length,
            from: from_radius,
            to: to_radius,
            lean,
            upright,
            single,
            first_until,
            second_from,
            near: from.z,
            near_slope,
            near_along,
            bulge,
            curve,
            reach,
            inner,
            nearest_end: to.z + to_radius,
            bounds: Bounds {
                left: min(from.x - from_radius, to.x - to_radius),
                top: min(from.y - from_radius, to.y - to_radius),
                right: max(from.x + from_radius, to.x + to_radius),
                bottom: max(from.y + from_radius, to.y + to_radius),
            },
        }
    }

    /// Measures how far a point is outside the outline (negative inside).
    fn measure(&self, px: f32, py: f32) -> Spot {
        match self.squash {
            None => self.spot::<false>([0.0; 3], px, py),
            Some(m) => self.spot::<true>(m, px, py),
        }
    }

    /// The same for many points. Written so that the processor can work on
    /// several of them at a time.
    fn measure_all<const N: usize>(&self, points: &Points<N>) -> Spots<N> {
        let mut spots = Spots {
            distance: [0.0; N],
            x: [0.0; N],
            square: [0.0; N],
        };
        self.measure_into(points, &mut spots);
        spots
    }

    fn measure_into<const N: usize>(&self, points: &Points<N>, spots: &mut Spots<N>) {
        let mut put = |at: usize, spot: Spot| {
            spots.distance[at] = spot.distance;
            spots.x[at] = spot.x;
            spots.square[at] = spot.square;
        };
        match self.squash {
            None => {
                for at in 0..N {
                    put(at, self.spot::<false>([0.0; 3], points.x[at], points.y[at]));
                }
            }
            Some(m) => {
                for at in 0..N {
                    put(at, self.spot::<true>(m, points.x[at], points.y[at]));
                }
            }
        }
    }

    /// Every choice in here is between numbers that are both worked out, not
    /// between two ways to go on, or it could not be done for several points at
    /// a time.
    #[inline(always)]
    fn spot<const SQUASHED: bool>(&self, m: [f32; 3], px: f32, py: f32) -> Spot {
        let (dx, dy) = (px - self.x, py - self.y);
        let (qx, qy) = if SQUASHED {
            (m[0] * dx + m[1] * dy, m[1] * dx + m[2] * dy)
        } else {
            (dx, dy)
        };
        let x = qx * self.axis[0] + qy * self.axis[1];
        let side = qy * self.axis[0] - qx * self.axis[1];
        let y = side.abs();

        // The nearest of the outline is on one of the circles at the ends, or
        // on the straight side between them.
        let slide = x * self.upright - y * self.lean;
        let first = slide <= self.first_until;
        let round = first | (slide >= self.second_from);
        let from_end = if first { x } else { x - self.length };
        let radius = if first { self.from } else { self.to };
        let l = sqrt(from_end * from_end + y * y);
        let straight = x * self.lean + y * self.upright - self.from;
        let mut distance = if round { l - radius } else { straight };
        if SQUASHED {
            // The direction straight out: along the axis, and across it.
            let apart = l > 1e-6;
            let along = if apart { from_end / l } else { 1.0 };
            let across = if apart { y / l } else { 0.0 };
            let along = if round { along } else { self.lean };
            let across = if round { across } else { self.upright };
            let across = if side < 0.0 { -across } else { across };
            let ox = along * self.axis[0] - across * self.axis[1];
            let oy = along * self.axis[1] + across * self.axis[0];
            let (gx, gy) = (m[0] * ox + m[1] * oy, m[1] * ox + m[2] * oy);
            distance /= sqrt(gx * gx + gy * gy);
        }
        Spot {
            distance,
            dx,
            dy,
            x,
            square: x * x + y * y,
        }
    }

    /// How near the front of the volume is at a point that was measured. Of
    /// all the balls along the axis, it takes the one whose front is nearest.
    fn near(&self, spot: &Spot) -> f32 {
        let t = if self.single {
            match self.inner {
                Inner::End(end) => end,
                Inner::Between(rise) => self.nearest_inside(spot.x, spot.square, rise),
            }
        } else {
            self.nearest_along(spot.x, spot.square)
        };
        self.front(t, spot.dx, spot.dy, spot.x, spot.square)
    }

    /// The same for many points.
    fn near_all<const N: usize>(&self, points: &Points<N>, spots: &Spots<N>) -> [f32; N] {
        let mut near = [0.0; N];
        let front = |at: usize, t: f32| {
            let (dx, dy) = (points.x[at] - self.x, points.y[at] - self.y);
            self.front(t, dx, dy, spots.x[at], spots.square[at])
        };
        if !self.single {
            for (at, near) in near.iter_mut().enumerate() {
                *near = front(at, self.nearest_along(spots.x[at], spots.square[at]));
            }
        } else if let Inner::End(end) = self.inner {
            for (at, near) in near.iter_mut().enumerate() {
                *near = front(at, end);
            }
        } else if let Inner::Between(rise) = self.inner {
            for (at, near) in near.iter_mut().enumerate() {
                let t = self.nearest_inside(spots.x[at], spots.square[at], rise);
                *near = front(at, t);
            }
        }
        near
    }

    /// How near the front of the ball at `t` along the axis is.
    #[inline(always)]
    fn front(&self, t: f32, dx: f32, dy: f32, x: f32, square: f32) -> f32 {
        let base = self.near + self.near_slope[0] * dx + self.near_slope[1] * dy;
        let radius = self.from + (self.to - self.from) * t;
        let l = self.length * t;
        let inside = radius * radius - (square - 2.0 * x * l + l * l);
        base + self.near_along * t + self.bulge * sqrt(max(inside, 0.0))
    }

    // Inside the ball at `t` its front is `sqrt(inside)` nearer than its middle,
    // and `inside` is `c + 2 * beta * t - curve * t * t`.

    /// Which ball has the nearest front, if neither end's circle holds the
    /// other's.
    #[inline(always)]
    fn nearest_along(&self, x: f32, square: f32) -> f32 {
        let beta = self.from * (self.to - self.from) + x * self.length;
        let middle = beta / self.curve;
        let widest = self.from * self.from - square + beta * middle;
        clamp(middle + self.reach * sqrt(max(widest, 0.0)), 0.0, 1.0)
    }

    /// The same if one does, and it may be any ball.
    fn nearest_inside(&self, x: f32, square: f32, rise: f32) -> f32 {
        let beta = self.from * (self.to - self.from) + x * self.length;
        self.nearest_between(beta, self.from * self.from - square, rise)
    }

    /// Where along the axis the nearest front is, from 0 to 1, when `curve` is
    /// not above zero.
    ///
    /// The balls that cover a point run from some ball up to the bigger end,
    /// and among them the front rises to one highest place and falls again. That
    /// place is where the slope is zero, which can be written in two ways. Each
    /// loses all its digits where the other is exact.
    fn nearest_between(&self, beta: f32, c: f32, rise: f32) -> f32 {
        let bigger = if self.from > self.to { 0.0 } else { 1.0 };
        let root = sqrt(max(beta * beta + c * self.curve, 0.0));
        let along = self.near_along;
        let t = if beta * along < 0.0 {
            let b = beta * self.bulge;
            (b * b - along * along * c) / (rise * (beta * rise - along * root))
        } else if self.curve < 0.0 {
            (beta + along * root / rise) / self.curve
        } else {
            bigger
        };
        // Beside the circle nothing covers the point, and there may be no such
        // place at all.
        if t < 0.0 {
            0.0
        } else if t <= 1.0 {
            t
        } else if t > 1.0 {
            1.0
        } else {
            bigger
        }
    }
}

/// A point as measured from one volume.
#[derive(Clone, Copy)]
struct Spot {
    distance: f32,
    dx: f32,
    dy: f32,
    /// How far along the axis it is, and its distance from the first end,
    /// squared.
    x: f32,
    square: f32,
}

/// Points looked at together.
struct Points<const N: usize> {
    x: [f32; N],
    y: [f32; N],
}

/// The same points as measured from one volume. See [`Spot`].
struct Spots<const N: usize> {
    distance: [f32; N],
    x: [f32; N],
    square: [f32; N],
}

/// A part ready to be drawn. Its outlines are in one list with those of all the
/// other shapes.
struct Shape {
    colour: [f32; 3],
    /// How much of what it covers it colours: 1, or less for an eye or a glint
    /// that is smaller than a pixel.
    strength: f32,
    blend: f32,
    nearer: f32,
    /// Where its runs of outlines are in the list of runs.
    runs: Range<usize>,
    bounds: Bounds,
    /// If the middle of a pixel is further out than this, it covers nothing of
    /// that pixel.
    clear: f32,
}

/// The shapes of one chicken, with everything that they are made of.
#[derive(Default)]
struct Shapes {
    list: Vec<Shape>,
    outlines: Vec<Outline>,
    /// Runs of outlines. See [`Part`].
    runs: Vec<Range<usize>>,
}

impl Shapes {
    fn fill(&mut self, parts: &[Part], colours: &Colours, scale: f32) {
        self.list.clear();
        self.outlines.clear();
        self.runs.clear();
        for part in parts {
            let is_eye = matches!(part.paint, Paint::Eye | Paint::Glint);
            let first_run = self.runs.len();
            let mut start = 0;
            for &end in &part.runs {
                let volumes = &part.volumes[start..end];
                start = end;
                if is_eye {
                    // Each eye is on its own, because they do not fade together.
                    self.add_eye(part, volumes, colours, scale);
                } else {
                    self.add_run(volumes.iter().copied(), scale);
                }
            }
            if !is_eye {
                self.add(part, first_run, 1.0, colours, scale);
            }
        }
    }

    fn add_run(&mut self, volumes: impl Iterator<Item = Volume>, scale: f32) {
        let start = self.outlines.len();
        self.outlines
            .extend(volumes.map(|volume| Outline::new(&volume, scale)));
        self.runs.push(start..self.outlines.len());
    }

    /// Makes a shape of the runs from `first_run` on.
    fn add(&mut self, part: &Part, first_run: usize, strength: f32, colours: &Colours, scale: f32) {
        let runs = first_run..self.runs.len();
        let Some(first) = self.runs.get(first_run) else {
            return;
        };
        let outlines = &self.outlines[first.start..];
        let Colour(colour) = colours.of(part.paint);
        let blend = part.blend * scale;
        // The corner of a pixel is less than 0.71 from its middle. A distance
        // is exact for a round volume. For a pressed one it is worked out where
        // the squash is undone, and there the pixel is stretched. How a filled
        // crease adds to that is not worth knowing.
        let stretch = outlines.iter().fold(1.0, |most, o| max(most, o.stretch));
        let clear = if blend > 0.0 && stretch > 1.0 {
            f32::MAX
        } else {
            stretch
        };
        self.list.push(Shape {
            colour: colour.map(|channel| f32::from(channel) / 255.0),
            strength,
            blend,
            nearer: part.nearer * scale,
            bounds: outlines
                .iter()
                .fold(Bounds::NONE, |all, o| all.around(o.bounds)),
            runs,
            clear,
        });
    }

    /// One eye or glint. They get smaller as they turn away and as they shut,
    /// and are gone before they would peek past the edge of the head as slivers.
    fn add_eye(&mut self, part: &Part, volumes: &[Volume], colours: &Colours, scale: f32) {
        let sooner = if part.paint == Paint::Eye { -0.7 } else { -1.3 };
        let shrunk = volumes.iter().map(|volume| {
            let toward = clamp(seen(volume.flat).z * 4.0 + sooner, 0.0, 1.0);
            Volume {
                from_radius: volume.from_radius * toward,
                to_radius: volume.to_radius * toward,
                ..*volume
            }
        });
        let widest = shrunk.clone().fold(0.0, |widest, volume| {
            max(widest, max(volume.from_radius, volume.to_radius) * scale)
        });
        // The edge of a shape is spread over a pixel, so even one with no size
        // at all would leave a grey dot. Fading the last half pixel away leaves
        // nothing behind and nothing that pops.
        let strength = clamp(widest * 2.0, 0.0, 1.0);
        if strength > 0.0 {
            let first_run = self.runs.len();
            self.add_run(shrunk, scale);
            self.add(part, first_run, strength, colours, scale);
        }
    }
}

/// What there is of one shape in a tile.
#[derive(Clone)]
struct Piece {
    shape: usize,
    /// Which volumes of it matter there, in [`Tiles::volumes`].
    volumes: Range<usize>,
    /// It covers the whole tile, so its edge need not be worked out.
    solid: bool,
}

/// What matters for each tile, one tile after the other.
#[derive(Default)]
struct Tiles {
    pieces: Vec<Piece>,
    /// Which outline, and whether it starts a new run.
    volumes: Vec<(usize, bool)>,
    /// What comes near the row of tiles being worked through: shapes, and where
    /// their volumes are in the list after it.
    row: Vec<(usize, Range<usize>)>,
    row_volumes: Vec<RowVolume>,
    /// Room to work one tile out in.
    found: Vec<Found>,
    highs: Vec<f32>,
}

/// One piece as seen from the points being looked at.
struct Covering<const N: usize> {
    distance: [f32; N],
    /// How much of each look it covers.
    cover: [f32; N],
    /// How near its front is, where something else covers the point as well.
    near: [f32; N],
    /// Where its measurements start, if it is not solid.
    spots: usize,
}

/// Looks at some points together, and keeps what it finds.
struct Eye<const N: usize> {
    points: Points<N>,
    /// Distance to the edge of the whole chicken.
    distance: [f32; N],
    /// Colour and alpha, with everything laid over each other.
    colour: [[f32; 4]; N],
    /// Which shape is in front, or [`NOTHING`].
    front: [u8; N],
    /// Whether surfaces are so close together here that which one is in front
    /// may change inside the pixel.
    unsure: [bool; N],
    /// What was found of each piece, in the order of the pieces.
    covering: Vec<Covering<N>>,
    spots: Vec<Spots<N>>,
    /// What covers one point, the nearest first: how near, how much of the look
    /// it covers, and which piece it is.
    layers: Vec<(f32, f32, usize)>,
}

/// Stands for no shape.
const NOTHING: u8 = u8::MAX;

impl<const N: usize> Default for Eye<N> {
    fn default() -> Self {
        Self {
            points: Points {
                x: [0.0; N],
                y: [0.0; N],
            },
            distance: [f32::MAX; N],
            colour: [[0.0; 4]; N],
            front: [NOTHING; N],
            unsure: [false; N],
            covering: Vec::new(),
            spots: Vec::new(),
            layers: Vec::new(),
        }
    }
}

#[expect(
    clippy::needless_range_loop,
    reason = "several lists of the same length are walked together"
)]
impl<const N: usize> Eye<N> {
    /// Looks at the points. `width` is how wide one look is, in pixels, and
    /// `volumes` is the list that the pieces refer to.
    fn look<'a>(
        &mut self,
        pieces: impl Iterator<Item = &'a Piece> + Clone,
        volumes: &[(usize, bool)],
        shapes: &Shapes,
        width: f32,
    ) {
        self.covering.clear();
        let mut used = 0;
        self.distance = [f32::MAX; N];
        self.colour = [[0.0; 4]; N];
        self.front = [NOTHING; N];
        self.unsure = [false; N];
        let mut count = [0u8; N];
        for piece in pieces.clone() {
            self.cover(piece, volumes, shapes, width, &mut used);
            let covering = &self.covering[self.covering.len() - 1];
            for at in 0..N {
                self.distance[at] = min(self.distance[at], covering.distance[at]);
                count[at] += u8::from(covering.cover[at] > 0.0);
            }
        }

        // What is in front only matters where parts overlap.
        if count.iter().any(|&count| count > 1) {
            for (index, piece) in pieces.clone().enumerate() {
                self.find_near(index, piece, volumes, shapes, &count);
            }
        }

        for (piece, covering) in pieces.clone().zip(&self.covering) {
            let colour = shapes.list[piece.shape].colour;
            for at in 0..N {
                let alone = (count[at] == 1) & (covering.cover[at] > 0.0);
                // Adding nothing is quicker than asking whether to.
                let share = if alone { covering.cover[at] } else { 0.0 };
                let [red, green, blue] = colour;
                for (into, value) in self.colour[at].iter_mut().zip([red, green, blue, 1.0]) {
                    *into += value * share;
                }
                self.front[at] = if alone {
                    piece.shape as u8
                } else {
                    self.front[at]
                };
            }
        }
        for at in (0..N).filter(|&at| count[at] > 1) {
            self.layers.clear();
            for (piece, covering) in pieces.clone().zip(&self.covering) {
                let (near, cover) = (covering.near[at], covering.cover[at]);
                if cover > 0.0 {
                    let place = self.layers.iter().position(|layer| near > layer.0);
                    let place = place.unwrap_or(self.layers.len());
                    self.layers.insert(place, (near, cover, piece.shape));
                }
            }
            self.front[at] = self.layers[0].2 as u8;
            self.unsure[at] = self
                .layers
                .windows(2)
                .any(|pair| pair[0].0 - pair[1].0 < CLOSE);
            for &(_, cover, shape) in &self.layers {
                under(&mut self.colour[at], shapes.list[shape].colour, cover);
                if self.colour[at][3] >= 1.0 {
                    break;
                }
            }
        }
    }

    /// Which of the pieces may cover some of the pixel around a point, one bit
    /// for each of the first 64.
    fn close(&self, at: usize, pieces: &[Piece], shapes: &Shapes) -> u64 {
        let mut close = 0;
        for (index, (piece, covering)) in pieces.iter().zip(&self.covering).enumerate().take(64) {
            let near = covering.distance[at] <= shapes.list[piece.shape].clear;
            close |= u64::from(near) << index;
        }
        close
    }

    /// Adds how much of each look a piece covers.
    fn cover(
        &mut self,
        piece: &Piece,
        volumes: &[(usize, bool)],
        shapes: &Shapes,
        width: f32,
        used: &mut usize,
    ) {
        self.covering.push(Covering {
            distance: [-1.0; N],
            cover: [1.0; N],
            near: [f32::MIN; N],
            spots: *used,
        });
        if piece.solid {
            return;
        }
        let shape = &shapes.list[piece.shape];
        let mut distance = [f32::MAX; N];
        let mut run = [f32::MAX; N];
        let mut runs = 0;
        for (index, &(volume, new_run)) in volumes[piece.volumes.clone()].iter().enumerate() {
            // Keep the measurements in place for the depth pass. Copying
            // three arrays per outline is expensive in a crowded tile.
            if *used == self.spots.len() {
                self.spots.push(Spots {
                    distance: [0.; N],
                    x: [0.; N],
                    square: [0.; N],
                });
            }
            let spots = &mut self.spots[*used];
            *used += 1;
            shapes.outlines[volume].measure_into(&self.points, spots);
            if new_run && index != 0 {
                if runs == 0 {
                    distance = run;
                } else {
                    join_all(&mut distance, &run, shape.blend);
                }
                runs += 1;
            }
            if new_run || index == 0 {
                run = spots.distance;
            } else {
                for (run, &distance) in run.iter_mut().zip(&spots.distance) {
                    *run = min(*run, distance);
                }
            }
        }
        if runs == 0 {
            distance = run;
        } else {
            join_all(&mut distance, &run, shape.blend);
        }
        let last = self.covering.len() - 1;
        let covering = &mut self.covering[last];
        for (into, &distance) in covering.cover.iter_mut().zip(&distance) {
            *into = cover(distance, width) * shape.strength;
        }
        covering.distance = distance;
    }

    /// Finds how near the front of a piece is, where it is not alone.
    fn find_near(
        &mut self,
        index: usize,
        piece: &Piece,
        volumes: &[(usize, bool)],
        shapes: &Shapes,
        count: &[u8; N],
    ) {
        let covering = &mut self.covering[index];
        let mut shared = [false; N];
        for at in 0..N {
            shared[at] = (count[at] > 1) & (covering.cover[at] > 0.0);
        }
        if !shared.contains(&true) {
            return;
        }
        let shape = &shapes.list[piece.shape];
        let volumes = &volumes[piece.volumes.clone()];
        let mut near = [f32::MIN; N];
        if piece.solid {
            for &(volume, _) in volumes {
                let outline = &shapes.outlines[volume];
                let spots = outline.measure_all(&self.points);
                let front = outline.near_all(&self.points, &spots);
                for at in 0..N {
                    let nearer = max(near[at], front[at]);
                    near[at] = if spots.distance[at] <= 0.0 {
                        nearer
                    } else {
                        near[at]
                    };
                }
            }
        } else {
            let spots = &self.spots[covering.spots..][..volumes.len()];
            let mut least = [f32::MAX; N];
            for spots in spots {
                for (least, &distance) in least.iter_mut().zip(&spots.distance) {
                    *least = min(*least, distance);
                }
            }
            // Inside a filled crease there is no volume to touch, so the front
            // bulges out from the nearest one as the crease gets deeper.
            let mut beside = [f32::MIN; N];
            let mut found = [false; N];
            for (&(volume, _), spots) in volumes.iter().zip(spots) {
                let mut matters = false;
                for at in 0..N {
                    let distance = spots.distance[at];
                    matters |= shared[at] & ((distance <= 0.0) | (distance == least[at]));
                }
                if !matters {
                    continue;
                }
                let front = shapes.outlines[volume].near_all(&self.points, spots);
                for at in 0..N {
                    let distance = spots.distance[at];
                    let nearer = max(near[at], front[at]);
                    near[at] = if distance <= 0.0 { nearer } else { near[at] };
                    // The first of those that are equally close.
                    let nearest = (distance == least[at]) & !found[at];
                    beside[at] = if nearest { front[at] } else { beside[at] };
                    found[at] |= nearest;
                }
            }
            for at in 0..N {
                let depth = max(-covering.distance[at], 0.0) * shape.blend;
                let bulging = beside[at] + sqrt(depth);
                near[at] = if near[at] == f32::MIN {
                    bulging
                } else {
                    near[at]
                };
            }
        }
        for near in &mut near {
            *near += shape.nearer;
        }
        covering.near = near;
    }
}

fn join(a: f32, b: f32, blend: f32) -> f32 {
    if a == f32::MAX {
        b
    } else {
        blend_min(a, b, blend).0
    }
}

/// Joins each of the first distances with the one in the same place.
fn join_all<const N: usize>(all: &mut [f32; N], others: &[f32; N], blend: f32) {
    if blend > 0.0 {
        for (a, &b) in all.iter_mut().zip(others) {
            *a = join(*a, b, blend);
        }
    } else {
        for (a, &b) in all.iter_mut().zip(others) {
            *a = join(*a, b, 0.0);
        }
    }
}

/// How much of a pixel, or of one look, is inside an edge.
#[inline]
fn cover(distance: f32, width: f32) -> f32 {
    clamp(0.5 - distance / width, 0.0, 1.0)
}

/// Puts a colour underneath what is already there.
#[inline]
fn under(top: &mut [f32; 4], colour: [f32; 3], alpha: f32) {
    let share = (1.0 - top[3]) * alpha;
    for (channel, value) in top.iter_mut().zip(colour) {
        *channel += value * share;
    }
    top[3] += share;
}

/// The soft shadow on the ground, straight below the chicken.
#[derive(Default)]
struct Shadow {
    outlines: Vec<Outline>,
    soft: f32,
    blend: f32,
    strength: f32,
    /// Which of the outlines are near the tile being drawn.
    near: Vec<usize>,
}

impl Shadow {
    /// Lays it out, and returns its edges.
    fn fill(&mut self, volumes: &[Volume], scale: f32, lift: f32) -> Bounds {
        let lift = max(lift, 0.0);
        // The ground is drawn flat here, as seen from straight above, and
        // squashed to the view's tilt when it is looked up.
        let flat = |p: Vec3| Vec3 {
            x: p.x,
            y: p.y / TILT_SIN,
            z: 0.0,
        };
        self.outlines.clear();
        self.outlines.extend(volumes.iter().map(|volume| {
            let volume = Volume::round(
                flat(volume.from),
                flat(volume.to),
                volume.from_radius,
                volume.to_radius,
            );
            Outline::new(&volume, scale)
        }));
        self.soft = (0.05 + 0.1 * lift) * scale;
        self.blend = 0.1 * scale;
        self.strength = SHADOW / (1.0 + 0.9 * lift);
        self.outlines
            .iter()
            .fold(Bounds::NONE, |all, o| all.around(o.bounds))
    }

    fn margin(&self) -> f32 {
        self.soft + self.blend * 0.5
    }

    /// Gets ready for a tile with its top left corner here.
    fn approach(&mut self, x: f32, y: f32) {
        let bounds = Bounds {
            left: x,
            top: y / TILT_SIN,
            right: x + TILE as f32,
            bottom: (y + TILE as f32) / TILT_SIN,
        };
        let margin = self.soft + self.blend;
        let touches = |outline: &Outline| outline.bounds.touches(&bounds, margin);
        self.near.clear();
        self.near
            .extend((0..self.outlines.len()).filter(|&index| touches(&self.outlines[index])));
    }

    /// How dark it is at each point. Down the screen is down in `y`.
    fn darkness<const N: usize>(&self, points: &Points<N>) -> [f32; N] {
        let points = Points {
            x: points.x,
            y: points.y.map(|y| y / TILT_SIN),
        };
        let mut distance = [f32::MAX; N];
        for &index in &self.near {
            let spots = self.outlines[index].measure_all(&points);
            join_all(&mut distance, &spots.distance, self.blend);
        }
        distance.map(|distance| {
            let t = clamp(0.5 - 0.5 * distance / self.soft, 0.0, 1.0);
            self.strength * t * t * (3.0 - 2.0 * t)
        })
    }
}

/// A pixel that may need a closer look.
struct Unsure {
    x: usize,
    y: usize,
    /// Distance from its middle to the edge of the whole chicken.
    distance: f32,
    /// The pieces of its tile, and which of them may cover some of the pixel.
    pieces: Range<usize>,
    close: u64,
}

/// Room to work in while drawing.
///
/// It holds nothing that has to be kept, so any one will do for any chicken. But
/// it is much less work to use the same one again than to make another.
#[derive(Default)]
pub struct Scratch {
    shapes: Shapes,
    shadow: Shadow,
    tiles: Tiles,
    fronts: Vec<u8>,
    unsure: Vec<Unsure>,
    tile_eye: Eye<TILE_AREA>,
    pixel_eye: Eye<PIXEL_LOOKS>,
}

/// What goes under the chicken.
struct Under<'a> {
    line: f32,
    line_colour: [f32; 3],
    shadow: &'a Shadow,
}

impl Under<'_> {
    /// Lays the line under the chicken, and the shadow under both. `distance` is
    /// how far each point is from the edge of the chicken.
    fn lay<const N: usize>(
        &self,
        points: &Points<N>,
        distance: &[f32; N],
        colours: &mut [[f32; 4]; N],
    ) {
        let open = |colours: &[[f32; 4]; N]| colours.iter().any(|colour| colour[3] < 1.0);
        if self.line > 0.0 && open(colours) {
            for (colour, distance) in colours.iter_mut().zip(distance) {
                if colour[3] < 1.0 {
                    under(colour, self.line_colour, cover(distance - self.line, 1.0));
                }
            }
        }
        if !self.shadow.near.is_empty() && open(colours) {
            let darkness = self.shadow.darkness(points);
            for (colour, darkness) in colours.iter_mut().zip(darkness) {
                if colour[3] < 1.0 {
                    under(colour, [0.0; 3], darkness);
                }
            }
        }
    }
}

fn bytes(colour: [f32; 4]) -> [u8; 4] {
    colour.map(|value| mix(0.5, 255.5, clamp(value, 0.0, 1.0)) as i32 as u8)
}

/// Draws the parts of one chicken, and the shadow thrown by `shade`. Returns
/// `None`, with the drawing left in any state, if there is nothing to draw.
#[expect(clippy::too_many_arguments, reason = "only the rig calls it")]
pub(crate) fn draw(
    parts: &[Part],
    shade: &[Volume],
    colours: &Colours,
    lift: f32,
    view: &View,
    finish: Finish,
    scratch: &mut Scratch,
    drawing: &mut Drawing,
) -> Option<()> {
    let scale = view.scale()?;
    let solid = parts.iter().flat_map(|part| &part.volumes);
    if !solid.chain(shade).all(Volume::is_sound) {
        return None;
    }
    let (line, line_colour) = finish.line();
    let line = line * view.density;

    let Scratch {
        shapes,
        shadow,
        tiles,
        fronts,
        unsure,
        tile_eye,
        pixel_eye,
    } = scratch;
    shapes.fill(parts, colours, scale);
    let shadow_bounds = shadow.fill(shade, scale, lift);

    // The picture is as big as the chicken and its shadow, and no bigger.
    let list = &shapes.list;
    let body = list
        .iter()
        .fold(Bounds::NONE, |all, shape| all.around(shape.bounds));
    let bulge = list
        .iter()
        .fold(0.0, |most, shape| max(most, shape.blend * 0.3));
    let margin = line + bulge + 1.0;
    let rim = shadow.margin() + 1.0;
    let left = min(body.left - margin, shadow_bounds.left - rim).floor();
    let top = min(body.top - margin, (shadow_bounds.top - rim) * TILT_SIN).floor();
    let right = max(body.right + margin, shadow_bounds.right + rim).ceil();
    let bottom = max(
        body.bottom + margin,
        (shadow_bounds.bottom + rim) * TILT_SIN,
    )
    .ceil();
    let (width, height) = size(left, top, right, bottom)?;
    fill(&mut drawing.pixels, 0, width * height * 4)?;
    fill(fronts, NOTHING, width * height)?;
    drawing.width = width;
    drawing.height = height;
    drawing.origin = [left as i32, top as i32];
    let pixels = drawing.pixels.as_chunks_mut::<4>().0;

    // First look: the middle of every pixel.
    tiles.clear();
    unsure.clear();
    for tile_top in (0..height).step_by(TILE) {
        tiles.start_row(shapes, top + tile_top as f32, line + 1.0);
        for tile_left in (0..width).step_by(TILE) {
            let (x, y) = (left + tile_left as f32, top + tile_top as f32);
            let pieces = tiles.add(shapes, x, y, line + 1.0);
            shadow.approach(x, y);
            if pieces.is_empty() && shadow.near.is_empty() {
                continue;
            }
            let columns = TILE.min(width - tile_left);
            let rows = tile_top..height.min(tile_top + TILE);
            if let [only] = &tiles.pieces[pieces.clone()]
                && only.solid
            {
                // Well inside a single part, so it is the same all over.
                let [red, green, blue] = shapes.list[only.shape].colour;
                let colour = bytes([red, green, blue, 1.0]);
                for row in rows {
                    let at = row * width + tile_left;
                    fronts[at..at + columns].fill(only.shape as u8);
                    pixels[at..at + columns].fill(colour);
                }
                tiles.forget(pieces);
                continue;
            }
            for at in 0..TILE_AREA {
                tile_eye.points.x[at] = left + (tile_left + at % TILE) as f32 + 0.5;
                tile_eye.points.y[at] = top + (tile_top + at / TILE) as f32 + 0.5;
            }
            tile_eye.look(
                tiles.pieces[pieces.clone()].iter(),
                &tiles.volumes,
                shapes,
                1.0,
            );
            let below = Under {
                line,
                line_colour,
                shadow,
            };
            below.lay(&tile_eye.points, &tile_eye.distance, &mut tile_eye.colour);

            let before = unsure.len();
            for row in 0..rows.len() {
                let at = (tile_top + row) * width + tile_left;
                let from = row * TILE;
                fronts[at..at + columns].copy_from_slice(&tile_eye.front[from..from + columns]);
                for column in 0..columns {
                    pixels[at + column] = bytes(tile_eye.colour[from + column]);
                    if tile_eye.unsure[from + column] {
                        unsure.push(Unsure {
                            x: tile_left + column,
                            y: tile_top + row,
                            distance: tile_eye.distance[from + column],
                            pieces: pieces.clone(),
                            close: tile_eye.close(
                                from + column,
                                &tiles.pieces[pieces.clone()],
                                shapes,
                            ),
                        });
                    }
                }
            }
            if unsure.len() == before {
                tiles.forget(pieces);
            }
        }
    }

    // Second look, only where the parts in front change from pixel to pixel.
    let wide = 1.0 / LOOKS as f32;
    for pixel in unsure.iter() {
        let (x, y) = (pixel.x, pixel.y);
        let at = y * width + x;
        let front = fronts[at];
        let calm = x > 0
            && y > 0
            && x + 1 < width
            && y + 1 < height
            && fronts[at - 1] == front
            && fronts[at + 1] == front
            && fronts[at - width] == front
            && fronts[at + width] == front;
        if calm {
            continue;
        }
        for look in 0..PIXEL_LOOKS {
            pixel_eye.points.x[look] = left + x as f32 + ((look % LOOKS) as f32 + 0.5) * wide;
            pixel_eye.points.y[look] = top + y as f32 + ((look / LOOKS) as f32 + 0.5) * wide;
        }
        let pieces = tiles.pieces[pixel.pieces.clone()].iter().enumerate();
        let close = pieces.filter(|(index, _)| *index >= 64 || pixel.close >> index & 1 == 1);
        pixel_eye.look(close.map(|(_, piece)| piece), &tiles.volumes, shapes, wide);
        let mut sum = [0.0; 4];
        for colour in &pixel_eye.colour {
            for (total, value) in sum.iter_mut().zip(colour) {
                *total += value;
            }
        }
        let mut colour = [sum.map(|total| total * wide * wide)];
        let points = Points {
            x: [left + x as f32 + 0.5],
            y: [top + y as f32 + 0.5],
        };
        shadow.approach(
            left + (x / TILE * TILE) as f32,
            top + (y / TILE * TILE) as f32,
        );
        let below = Under {
            line,
            line_colour,
            shadow,
        };
        below.lay(&points, &[pixel.distance], &mut colour);
        pixels[at] = bytes(colour[0]);
    }
    Some(())
}

/// The width and height of a picture with these edges, or `None` if it is empty,
/// too large or too far away. The edges are whole numbers.
fn size(left: f32, top: f32, right: f32, bottom: f32) -> Option<(usize, usize)> {
    let near = |edge: f32| edge.abs() <= FURTHEST;
    if ![left, top, right, bottom].into_iter().all(near) || right <= left || bottom <= top {
        return None;
    }
    let (width, height) = ((right - left) as usize, (bottom - top) as usize);
    let area = width.checked_mul(height)?;
    (area <= MOST_PIXELS).then_some((width, height))
}

/// Fills a list with the same thing many times, or returns `None` if there is no
/// memory for it.
fn fill<T: Clone>(list: &mut Vec<T>, value: T, count: usize) -> Option<()> {
    list.clear();
    list.try_reserve_exact(count).ok()?;
    list.resize(count, value);
    Some(())
}

/// A volume that comes near a row of tiles.
struct RowVolume {
    bounds: Bounds,
    volume: usize,
    run: usize,
}

/// A volume that touches a tile.
struct Found {
    volume: usize,
    new_run: bool,
    /// From its edge to the middle of the tile.
    distance: f32,
    /// Its front is nowhere further than `low` or nearer than `high` here.
    /// `low` is only known if it covers the whole tile.
    low: f32,
    high: f32,
}

impl Outline {
    /// How far and how near the front gets in a tile around `x`, `y`.
    fn range(&self, x: f32, y: f32, middle: &Spot) -> (f32, f32) {
        let nearest = max(self.near + self.from, self.nearest_end);
        if middle.distance > -1.0 {
            return (f32::MIN, nearest);
        }
        let half = TILE as f32 / 2.0;
        let corners = Points {
            x: [-half, half, -half, half].map(|dx| x + dx),
            y: [-half, -half, half, half].map(|dy| y + dy),
        };
        let spots = self.measure_all(&corners);
        if spots.distance.iter().any(|&distance| distance > -0.75) {
            return (f32::MIN, nearest);
        }
        let low = self
            .near_all(&corners, &spots)
            .into_iter()
            .fold(f32::MAX, min);
        // The front of a rounded volume only ever curves away. So inside the
        // tile it is never further than at the furthest corner, and it can rise
        // above the middle by no more than it falls on the opposite side.
        let high = 2.0 * self.near(middle) - low;
        (low, min(high, nearest))
    }
}

impl Tiles {
    fn clear(&mut self) {
        self.pieces.clear();
        self.volumes.clear();
    }

    /// Drops the tile that was added last.
    fn forget(&mut self, pieces: Range<usize>) {
        if let Some(first) = self.pieces.get(pieces.start) {
            self.volumes.truncate(first.volumes.start);
        }
        self.pieces.truncate(pieces.start);
    }

    /// Gets ready for the row of tiles with its top edge at `y`, so that each of
    /// them only has to look through what comes near the row.
    fn start_row(&mut self, shapes: &Shapes, y: f32, margin: f32) {
        self.row.clear();
        self.row_volumes.clear();
        for (index, shape) in shapes.list.iter().enumerate() {
            let margin = margin + shape.blend;
            let row = Bounds {
                left: f32::MIN,
                top: y,
                right: f32::MAX,
                bottom: y + TILE as f32,
            };
            if !shape.bounds.touches(&row, margin) {
                continue;
            }
            let start = self.row_volumes.len();
            for run in shape.runs.clone() {
                for volume in shapes.runs[run].clone() {
                    let bounds = shapes.outlines[volume].bounds;
                    if bounds.touches(&row, margin) {
                        self.row_volumes.push(RowVolume {
                            bounds,
                            volume,
                            run,
                        });
                    }
                }
            }
            self.row.push((index, start..self.row_volumes.len()));
        }
    }

    /// Finds the volumes that can be seen in, or can change, the tile with its
    /// top left corner at `x`, `y`, in the row that was started. Returns where
    /// its pieces are.
    fn add(&mut self, shapes: &Shapes, x: f32, y: f32, margin: f32) -> Range<usize> {
        let bounds = Bounds {
            left: x,
            top: y,
            right: x + TILE as f32,
            bottom: y + TILE as f32,
        };
        let (x, y) = (x + TILE as f32 / 2.0, y + TILE as f32 / 2.0);
        let Self {
            pieces,
            volumes,
            row,
            row_volumes,
            found,
            highs,
        } = self;
        let first = pieces.len();
        // How near each piece gets, and the furthest that a solid one gets.
        highs.clear();
        let mut wall = f32::MIN;
        for (index, near_row) in row.iter() {
            let index = *index;
            let shape = &shapes.list[index];
            let margin = margin + shape.blend;
            if !shape.bounds.touches(&bounds, margin) {
                continue;
            }
            found.clear();
            let (mut closest, mut low, mut high) = (f32::MAX, f32::MIN, f32::MIN);
            let mut last_run = usize::MAX;
            for near in &row_volumes[near_row.clone()] {
                if near.bounds.touches(&bounds, margin) {
                    let outline = &shapes.outlines[near.volume];
                    let middle = outline.measure(x, y);
                    let range = outline.range(x, y, &middle);
                    closest = min(closest, middle.distance);
                    low = max(low, range.0);
                    if middle.distance <= TILE_REACH {
                        high = max(high, range.1);
                    }
                    found.push(Found {
                        volume: near.volume,
                        new_run: near.run != last_run,
                        distance: middle.distance,
                        low: range.0,
                        high: range.1,
                    });
                    last_run = near.run;
                }
            }
            if closest - TILE_REACH > margin {
                continue;
            }

            let from = volumes.len();
            let solid = low > f32::MIN;
            if solid {
                // Only what may be in front counts.
                for each in found.iter() {
                    if each.distance <= TILE_REACH && (each.high >= low || each.low == low) {
                        volumes.push((each.volume, false));
                    }
                }
                wall = max(wall, low + shape.nearer);
            } else {
                // A volume that is never touched here, and is always further off
                // than the closest one by more than the blend, changes nothing.
                let far = max(1.0, closest + TILE_REACH + shape.blend) + TILE_REACH;
                let mut new_run = false;
                for each in found.iter() {
                    new_run |= each.new_run;
                    if each.distance <= far {
                        volumes.push((each.volume, new_run));
                        new_run = false;
                    }
                }
                // A filled crease can stand out in front of what it joins.
                for each in found.iter() {
                    high = max(high, each.high + shape.blend);
                }
            }
            highs.push(high + shape.nearer);
            pieces.push(Piece {
                shape: index,
                volumes: from..volumes.len(),
                solid,
            });
        }
        // What is behind a solid piece everywhere in the tile is never seen.
        let mut kept = first;
        for index in first..pieces.len() {
            if highs[index - first] >= wall {
                pieces.swap(kept, index);
                kept += 1;
            }
        }
        pieces.truncate(kept);
        first..kept
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maths::vec3;

    /// Plain made-up numbers from 0 to 1, the same on every run.
    struct Dice(u32);

    impl Dice {
        fn roll(&mut self, low: f32, high: f32) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            mix(low, high, (self.0 >> 16) as f32 / 65_536.0)
        }

        fn spot(&mut self, size: f32) -> Vec3 {
            let mut roll = || self.roll(-size, size);
            vec3(roll(), roll(), roll())
        }
    }

    #[test]
    fn a_picture_is_never_too_large() {
        let side = 2048.0;
        assert_eq!(size(-5.0, 3.0, side - 5.0, side + 3.0), Some((2048, 2048)));
        assert_eq!(size(0.0, 0.0, side + 1.0, side), None);
        assert_eq!(size(-FURTHEST, 0.0, 9.0 - FURTHEST, 2.0), Some((9, 2)));
        assert_eq!(size(-FURTHEST - 1.0, 0.0, 9.0 - FURTHEST, 2.0), None);
        assert_eq!(size(-FURTHEST, -FURTHEST, FURTHEST, FURTHEST), None);

        // Nothing in it, and what is left of the edges when there are no volumes.
        assert_eq!(size(4.0, 0.0, 4.0, 9.0), None);
        assert_eq!(size(f32::MAX, f32::MAX, f32::MIN, f32::MIN), None);
        for wrong in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(size(wrong, 0.0, 9.0, 9.0), None);
            assert_eq!(size(0.0, 0.0, 9.0, wrong), None);
        }
    }

    #[test]
    fn asking_for_impossible_memory_is_not_a_crash() {
        assert!(fill(&mut Vec::new(), 0u8, usize::MAX).is_none());
    }

    fn paint(parts: &[Part], scale: f32) -> Drawing {
        let red = &crate::chickens()[0];
        let view = View {
            points_per_unit: scale,
            density: 1.0,
        };
        let mut drawing = Drawing::default();
        let mut scratch = Scratch::default();
        draw(
            parts,
            &[],
            &red.colours,
            0.0,
            &view,
            Finish::Plain,
            &mut scratch,
            &mut drawing,
        )
        .unwrap();
        drawing
    }

    /// A head-sized ball with an eye on it, turned `turn` away from the viewer.
    fn face(paint: Paint, radius: f32, turn: f32) -> [Part; 2] {
        let mut skin = Part::new(Paint::Body, 0.0);
        skin.run([Volume::ball(vec3(0.0, 0.0, 0.0), 0.3)]);
        let out = from_seen(vec3(crate::maths::sin(turn), 0.0, crate::maths::cos(turn)));
        let mut eye = Part::new(paint, 0.0).nearer(0.05);
        eye.run([Volume::ball(out * 0.3, radius).pressed(out, 0.26)]);
        [skin, eye]
    }

    /// The most that any byte differs between two pictures, each laid down where
    /// it belongs.
    fn most_changed(a: &Drawing, b: &Drawing) -> u8 {
        let laid = |drawing: &Drawing| {
            let mut sheet = vec![0u8; 100 * 100 * 4];
            for (row, line) in drawing.pixels.chunks(drawing.width * 4).enumerate() {
                let y = (drawing.origin[1] + 50) as usize + row;
                let at = (y * 100 + (drawing.origin[0] + 50) as usize) * 4;
                sheet[at..at + line.len()].copy_from_slice(line);
            }
            sheet
        };
        let (a, b) = (laid(a), laid(b));
        a.iter().zip(&b).map(|(a, b)| a.abs_diff(*b)).max().unwrap()
    }

    #[test]
    fn an_eye_with_no_size_leaves_nothing_behind() {
        for scale in [40.0, 96.0, 200.0] {
            for paint in [Paint::Eye, Paint::Glint] {
                let bare = paint_bare(scale);
                // Shut, and open but looking away.
                for (radius, turn) in [(0.0, 0.0), (0.0, 0.8), (0.05, 1.5), (0.05, 2.5)] {
                    let drawn = paint_face(paint, radius, turn, scale);
                    assert_eq!(drawn, bare, "{paint:?} of {radius} at {turn}");
                }
            }
        }
    }

    fn paint_bare(scale: f32) -> Drawing {
        paint(&face(Paint::Eye, 0.0, 0.0)[..1], scale)
    }

    fn paint_face(what: Paint, radius: f32, turn: f32, scale: f32) -> Drawing {
        paint(&face(what, radius, turn), scale)
    }

    #[test]
    fn eyes_go_little_by_little() {
        let scale = 96.0;
        // Shrinking, as in a blink, and turning away.
        let shrinking = |step: usize| paint_face(Paint::Glint, step as f32 * 1e-4, 0.3, scale);
        let turning = |step: usize| {
            let turn = 1.0 + (400 - step) as f32 * 1e-3;
            paint_face(Paint::Eye, 0.04, turn, scale)
        };
        for look in [&shrinking as &dyn Fn(usize) -> Drawing, &turning] {
            let mut before = paint_bare(scale);
            assert_eq!(most_changed(&look(0), &before), 0);
            let (mut most, mut total) = (0, 0);
            for step in 1..=400 {
                let drawn = look(step);
                let changed = most_changed(&before, &drawn);
                most = most.max(changed);
                total += u32::from(changed);
                before = drawn;
            }
            assert!(most <= 12, "one step changes a pixel by {most}");
            assert!(total > 200, "it never showed: {total}");
        }
    }

    /// Undoes [`seen`], to place things by where the viewer sees them.
    fn from_seen(p: Vec3) -> Vec3 {
        let (s, c) = (TILT_SIN, crate::view::TILT_COS);
        vec3(p.x, p.y * s + p.z * c, p.z * s - p.y * c)
    }

    /// How near the front is, from its meaning alone: for each of very many
    /// balls along the axis, pressed flat, where a line from the viewer meets
    /// it. `None` if it misses them all.
    fn front_by_brute_force(volume: &Volume, x: f32, y: f32) -> Option<f32> {
        const BALLS: usize = 1500;
        let (from, to, n) = (seen(volume.from), seen(volume.to), seen(volume.flat));
        let k = 1.0 / (volume.thin * volume.thin) - 1.0;
        let mut nearest: Option<f32> = None;
        for ball in 0..=BALLS {
            let t = ball as f32 / BALLS as f32;
            let middle = from.mix(to, t);
            let radius = mix(volume.from_radius, volume.to_radius, t);
            // |d|^2 + k (d . n)^2 = r^2, solved for the depth of d.
            let (dx, dy) = (x - middle.x, y - middle.y);
            let flat = dx * n.x + dy * n.y;
            let (a, b) = (1.0 + k * n.z * n.z, k * flat * n.z);
            let c = dx * dx + dy * dy + k * flat * flat - radius * radius;
            let inside = b * b - a * c;
            if inside >= 0.0 {
                let near = middle.z + (sqrt(inside) - b) / a;
                nearest = Some(nearest.map_or(near, |before| max(before, near)));
            }
        }
        nearest
    }

    /// Volumes of every kind: round and pressed, long and short, seen from the
    /// side and from the tip, with one circle just inside the other's edge.
    fn volumes() -> Vec<Volume> {
        let mut dice = Dice(3);
        let mut volumes = Vec::new();
        for index in 0..240 {
            let from = dice.spot(1.0);
            let (r0, r1) = (dice.roll(4.0, 20.0), dice.roll(1.0, 20.0));
            let step = match index % 4 {
                // Almost straight at the viewer, or straight away.
                0 => vec3(dice.roll(-3.0, 3.0), dice.roll(-3.0, 3.0), 0.0),
                // One circle touches the other from inside, give or take.
                1 => vec3((r0 - r1) * dice.roll(0.98, 1.02), 0.0, 0.0),
                2 => vec3(0.0, 0.0, 0.0),
                _ => dice.spot(25.0),
            };
            let step = step + vec3(0.0, 0.0, dice.roll(-40.0, 40.0));
            let volume = Volume::round(from_seen(from), from_seen(from + step), r0, r1);
            volumes.push(if index % 8 < 4 {
                volume
            } else {
                let flat = dice.spot(1.0).unit_or(vec3(0.0, 0.0, 1.0));
                volume.pressed(flat, dice.roll(0.25, 0.9))
            });
        }
        volumes
    }

    #[test]
    fn the_front_is_the_nearest_ball_of_them_all() {
        // The review's example: radius 2 at depth 0 to radius 1 at depth 2,
        // seen straight at the tip, 1.2 from the middle. Worked out by hand.
        let tip = Volume::round(
            vec3(0.0, 0.0, 0.0),
            from_seen(vec3(0.0, 0.0, 2.0)),
            2.0,
            1.0,
        );
        let outline = Outline::new(&tip, 1.0);
        let near = outline.near(&outline.measure(1.2, 0.0));
        assert!((near - 1.921_11).abs() < 2e-3, "{near}");

        let mut single = [0; 2];
        for volume in volumes() {
            let outline = Outline::new(&volume, 1.0);
            for step in 0..200 {
                let across =
                    |share: usize, low: f32, high: f32| mix(low, high, (share as f32 + 0.5) / 15.0);
                let bounds = outline.bounds;
                let x = across(step % 15, bounds.left, bounds.right);
                let y = across(step / 15, bounds.top, bounds.bottom);
                let spot = outline.measure(x, y);
                if spot.distance > -0.05 {
                    continue;
                }
                let near = outline.near(&spot);
                let expected = front_by_brute_force(&volume, x, y).unwrap();
                assert!(
                    (near - expected).abs() < 0.02,
                    "{near} is not {expected} at {x}, {y} of {volume:?}"
                );
                if outline.single {
                    single[usize::from(matches!(outline.inner, Inner::Between(_)))] += 1;
                }
            }
        }
        assert!(single.iter().all(|&count| count > 500), "{single:?}");
    }

    #[test]
    fn a_tile_knows_how_near_its_volumes_get() {
        let mut full = 0;
        for volume in volumes() {
            let outline = Outline::new(&volume, 1.0);
            for (dx, dy) in [(0.0, 0.0), (4.0, -3.0), (-6.0, 5.0), (9.0, 9.0)] {
                let middle = outline.bounds;
                let x = mix(middle.left, middle.right, 0.5) + dx;
                let y = mix(middle.top, middle.bottom, 0.5) + dy;
                let (low, high) = outline.range(x, y, &outline.measure(x, y));
                full += usize::from(low > f32::MIN);
                for step in 0..81 {
                    let half = TILE as f32 / 2.0;
                    let px = x + mix(-half, half, (step % 9) as f32 / 8.0);
                    let py = y + mix(-half, half, (step / 9) as f32 / 8.0);
                    let Some(near) = front_by_brute_force(&volume, px, py) else {
                        assert_eq!(low, f32::MIN);
                        continue;
                    };
                    assert!(
                        low <= near + 0.02 && near <= high + 0.02,
                        "{near} is not from {low} to {high} at {px}, {py} of {volume:?}"
                    );
                }
            }
        }
        assert!(full > 200, "{full}");
    }
}
