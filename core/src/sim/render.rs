//! A fixed transparent margin lets the app move a small window without
//! resizing it on every wing beat. The origin in a Drawing is in pixels.
mod frames;
mod letters;
use letters::Letters;
pub(super) use letters::{Stream, Trail};

use super::egg::Shell;
use super::{
    ChickenId, Picture, PixelOrder, Point, catalog::rig, desktop::Place, motion, tuning::FINISH,
};
use crate::{
    Drawing, Pose,
    maths::{ease, max},
};
use std::ops::Range;
use std::sync::{LazyLock, OnceLock};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct BirdPicture {
    pub pose: Pose,
    pub letters: Option<Letters>,
    pub nested: bool,
    pub shift: i8,
}

#[cfg(test)]
impl From<Pose> for BirdPicture {
    fn from(pose: Pose) -> Self {
        Self {
            pose,
            letters: None,
            nested: false,
            shift: 0,
        }
    }
}

const MARGIN_BOX: f32 = 3.0;
const GROUND: f32 = 0.72;
// A tucked hatchling needs no runway below its feet. Use the same
// bitmap, with more of its transparent margin above the crest.
const NEST_GROUND: f32 = 0.89;
const SIDE_ROOM: f32 = 0.36;
const MAX_SIDE: u32 = 1024;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Subject {
    Chicken(ChickenId, BirdPicture, f32),
    Egg(ChickenId, f32, Shell),
    Feather(ChickenId, f32, f32),
}

impl Subject {
    fn extent(self) -> f32 {
        match self {
            Self::Chicken(_, _, size) => size * MARGIN_BOX,
            Self::Egg(_, size, shell) => size * if shell.split > 0. { 1.25 } else { 0.5 },
            Self::Feather(_, size, _) => size * 0.36,
        }
    }
    fn anchor(self) -> f32 {
        match self {
            Self::Chicken(_, picture, _) if picture.nested => NEST_GROUND,
            Self::Chicken(..) => GROUND,
            _ => 0.5,
        }
    }
}

/// Repeating pictures, distinct from the actions that produce them.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Cycle {
    Watch,
    Sleep(f32, bool, i8),
    Scan,
    GroundPeck,
    Forage,
}

/// Keep two reusable buffers to distinguish movement from a pixel change.
#[derive(Default)]
pub(super) struct Image {
    pub id: u32,
    corner: Point,
    extent: f32,
    side: u32,
    pixels: Vec<u8>,
    scratch: Vec<u8>,
    // Only a chicken needs the rasterizer's working memory.
    raster: Option<Box<(crate::Scratch, Drawing)>>,
    last: Option<(Subject, f32)>,
    frames: frames::Frames,
    #[cfg(test)]
    pub draws: usize,
    changed: bool,
}

impl Image {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            ..Self::default()
        }
    }

    pub fn bird(
        &mut self,
        place: Place,
        id: ChickenId,
        pose: BirdPicture,
        size: f32,
        order: PixelOrder,
        cycle: Option<Cycle>,
    ) {
        self.frames.select(id, size, place, order, cycle);
        self.update(place, Subject::Chicken(id, pose, size), order);
    }

    pub fn update(&mut self, place: Place, subject: Subject, order: PixelOrder) {
        let requested = place.units * place.pixels;
        // Cap the raster, keeping the desktop size and the ground anchor.
        let limit = MAX_SIDE as f32 / subject.extent();
        let density = crate::maths::min(requested, limit);
        let side = libm::roundf(subject.extent() * density) as u32;
        if !(1..=MAX_SIDE).contains(&side) {
            self.changed = !self.pixels.is_empty();
            self.side = 0;
            self.extent = 0.;
            self.pixels.clear();
            self.last = None;
            return;
        }
        let pixels = if requested > limit {
            density / place.units
        } else {
            place.pixels
        };
        self.extent = side as f32 / pixels;
        // Use empty space on the opposite side for a rising trail near
        // a corner. Move the anchor and the bitmap together.
        let shift = match subject {
            Subject::Chicken(_, picture, size) => {
                (picture.shift as f32 * SIDE_ROOM * size * density).round() as i32
            }
            _ => 0,
        };
        let origin = [
            side as i32 / 2 - shift,
            libm::roundf(side as f32 * subject.anchor()) as i32,
        ];
        self.corner = Point {
            x: place.position.x - origin[0] as f32 / pixels,
            y: place.position.y - origin[1] as f32 / pixels,
        };
        if self.last == Some((subject, density)) {
            self.changed = false;
            return;
        }
        self.scratch.clear();
        self.scratch.resize(side as usize * side as usize * 4, 0);
        let restored = match subject {
            Subject::Chicken(_, pose, _) => self.frames.restore(pose.pose, &mut self.scratch),
            _ => false,
        };
        if !restored {
            #[cfg(test)]
            {
                self.draws += 1;
            }
            let mut rows = 0..self.scratch.len();
            match subject {
                Subject::Chicken(id, picture, size) => {
                    let rig = rig(id);
                    let (scratch, drawing) = self.raster.get_or_insert_with(Box::default).as_mut();
                    rig.draw_into(
                        &picture.pose,
                        &rig.view_for_height(size, density),
                        FINISH,
                        scratch,
                        drawing,
                    );
                    rows = place_drawing(&mut self.scratch, side, origin, drawing);
                }
                Subject::Egg(id, _, shell) => effect(
                    &mut self.scratch,
                    side,
                    id,
                    1. - ease(shell.split),
                    Some(shell),
                ),
                Subject::Feather(id, _, alpha) => effect(&mut self.scratch, side, id, alpha, None),
            }
            convert(&mut self.scratch[rows.clone()], order);
            if let Subject::Chicken(_, pose, _) = subject {
                self.frames.remember(pose.pose, &self.scratch, rows);
            }
        }
        // The breathing body repeats at 10 Hz. Composite only the handful
        // of ink pixels that move between those samples.
        if let Subject::Chicken(
            id,
            BirdPicture {
                letters: Some(letters),
                ..
            },
            size,
        ) = subject
        {
            for letter in letters.into_iter().flatten().rev() {
                let _fresh = self.frames.letter(letter, &mut self.scratch, || {
                    letter.raster(
                        side,
                        origin,
                        density,
                        size,
                        rig(id),
                        order == PixelOrder::Bgra,
                    )
                });
                #[cfg(test)]
                {
                    self.draws += usize::from(_fresh);
                }
            }
        }
        self.changed = self.pixels != self.scratch;
        if self.changed {
            std::mem::swap(&mut self.pixels, &mut self.scratch);
        }
        self.side = side;
        self.last = Some((subject, density));
    }

    pub fn picture(&self) -> Picture<'_> {
        Picture {
            id: self.id,
            x: self.corner.x,
            y: self.corner.y,
            w: self.extent,
            h: self.extent,
            width_px: self.side,
            height_px: self.side,
            pixels: &self.pixels,
            changed: self.changed,
        }
    }
}

fn convert(pixels: &mut [u8], order: PixelOrder) {
    if order == PixelOrder::Bgra {
        for p in pixels.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
        }
    }
}

// Return the byte range of the rows we touched. The large transparent
// margins above and below need neither conversion nor compression.
fn place_drawing(
    pixels: &mut [u8],
    side: u32,
    anchor: [i32; 2],
    drawing: &Drawing,
) -> Range<usize> {
    let left = anchor[0] + drawing.origin[0];
    let top = anchor[1] + drawing.origin[1];
    let x = left.max(0) as usize;
    let skip = (-left).max(0) as usize;
    let width = drawing
        .width
        .saturating_sub(skip)
        .min((side as usize).saturating_sub(x));
    if width == 0 {
        return 0..0;
    }
    let first = top.clamp(0, side as i32);
    let end = (top + drawing.height as i32).clamp(0, side as i32);
    for y in first..end {
        let row = (y - top) as usize;
        let start = (row * drawing.width + skip) * 4;
        let dest = (y as usize * side as usize + x) * 4;
        pixels[dest..dest + width * 4].copy_from_slice(&drawing.pixels[start..start + width * 4]);
    }
    let stride = side as usize * 4;
    first as usize * stride..end as usize * stride
}

// Measure the whole turn once, including the ends of every crest and tail.
// The projected sphere at each end of a taper bounds the pressed shape too.
struct Fit {
    height: f32,
    ground: f32,
}

static FITS: LazyLock<Vec<OnceLock<Fit>>> = LazyLock::new(|| {
    super::catalog::CHICKENS
        .iter()
        .map(|_| OnceLock::new())
        .collect()
});

fn measure(rig: &crate::Rig) -> Fit {
    let view = rig.view_for_height(1., 1.);
    let mut half = 0.;
    let mut above = 0.;
    let mut below = 0.29; // Allow for the soft shadow below the feet.
    for i in 0..144 {
        let pose = motion::picker(rig, i as f32 / 144.);
        for part in rig.parts(&pose) {
            for v in part.volumes {
                for (at, r) in [(v.from, v.from_radius), (v.to, v.to_radius)] {
                    let [x, y] = view.to_desktop(pose.to_world(at));
                    let radius = r * view.points_per_unit;
                    half = max(half, x.abs() + radius);
                    above = max(above, radius - y);
                    below = max(below, radius + y);
                }
            }
        }
    }
    let height = 0.88 / max(2. * half, above + below);
    Fit {
        height,
        ground: 0.5 + 0.5 * height * (above - below),
    }
}

pub(super) fn preview(id: ChickenId, phase: f32, side: u32, order: PixelOrder) -> Vec<u8> {
    if !(1..=MAX_SIDE).contains(&side) {
        return vec![];
    }
    let rig = rig(id);
    let pose = motion::picker(rig, phase);
    let fit = FITS[id.0 as usize].get_or_init(|| measure(rig));
    let view = rig.view_for_height(fit.height * side as f32, 1.);
    let drawing = rig.draw(&pose, &view, FINISH);
    let mut pixels = vec![0; side as usize * side as usize * 4];
    let rows = place_drawing(
        &mut pixels,
        side,
        [side as i32 / 2, (side as f32 * fit.ground).round() as i32],
        &drawing,
    );
    convert(&mut pixels[rows], order);
    pixels
}

// Sample a tapered shell or curved vane and quill. Apply opacity once to
// the whole object, including the joins between its colours.
fn effect(pixels: &mut [u8], side: u32, id: ChickenId, alpha: f32, egg: Option<Shell>) {
    let sq = |v: f32| v * v;
    let c = &rig(id).chicken().colours;
    let tint =
        std::array::from_fn(|i| ((3 * u16::from(c.glint.0[i]) + u16::from(c.beak.0[i])) / 4) as u8);
    let angle = egg.map_or_else(|| 0.78 * libm::cosf(9. * alpha), |shell| shell.tilt);
    let (s, cos) = (libm::sinf(angle), libm::cosf(angle));
    let n = side as usize;
    for (index, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let mut sum = [0u32; 4];
        for dy in [0.25, 0.75] {
            for dx in [0.25, 0.75] {
                let x = (index % n) as f32 + dx;
                let y = (index / n) as f32 + dy;
                let radius = crate::maths::max(n as f32 - 2., 1.);
                let (x, y) = ((x - 0.5 * n as f32) / radius, (y - 0.5 * n as f32) / radius);
                let (rgb, a) = if let Some(shell) = egg {
                    // Two broken halves arc apart and fall to either side.
                    let spread = shell.split;
                    let factor = if spread > 0. { 2.5 } else { 1. };
                    let ground = y * factor;
                    let side = x.signum();
                    let x = x * factor - side * 0.63 * ease(spread * 2.);
                    let y =
                        ground - 0.12 * spread + 0.24 * libm::sinf(std::f32::consts::PI * spread);
                    let (x, y) = (cos * x + s * y, cos * y - s * x);
                    let seam = 0.052 * libm::sinf(29. * y);
                    let r = 0.258 * (1. + 0.42 * y);
                    if sq(x / r) + sq((y + 0.02) / 0.345) < 1. {
                        if spread > 0. && side * (x - seam) < 0. {
                            continue;
                        }
                        (
                            if (x - seam).abs() < 0.026 && y < -0.37 + shell.crack * 0.74 {
                                c.beak.0
                            } else if sq((x + 0.04) / 0.26) + sq((y + 0.07) / 0.35) > 1. {
                                tint
                            } else {
                                c.glint.0
                            },
                            255,
                        )
                    } else {
                        let shade =
                            crate::maths::max(1. - sq(x / 0.4) - sq((ground - 0.31) / 0.105), 0.);
                        ([0; 3], (shade * 52.) as u32)
                    }
                } else {
                    let (u, v) = (cos * x + s * y, cos * y - s * x);
                    let d = u - 0.72 * v * v + 0.055;
                    if d.abs() < 0.022 && (-0.29..0.42).contains(&v) {
                        (c.glint.0, 255)
                    } else if sq(d / 0.16) + sq((v + 0.065) / 0.335) < 1. {
                        (if d > 0. { c.wing.0 } else { c.cape.0 }, 255)
                    } else {
                        continue;
                    }
                };
                for (total, channel) in sum.iter_mut().zip([rgb[0], rgb[1], rgb[2], 255]) {
                    *total += u32::from(channel) * a;
                }
            }
        }
        *pixel = sum.map(|v| (v as f32 * alpha / (4. * 255.) + 0.5) as u8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_chicken_stays_visible_and_anchored() {
        for info in super::super::catalog::CHICKENS.iter() {
            let mut image = Image::new(9);
            let rig = rig(info.id);
            let bird = Subject::Chicken(info.id, rig.rest_pose().into(), 84. * rig.height());
            for units in [3.5, 4., 5.] {
                let place = Place {
                    position: Point { x: -110., y: -80. },
                    units,
                    pixels: 1.,
                };
                image.update(place, bird, PixelOrder::Bgra);
                let p = image.picture();
                assert!((1..=MAX_SIDE).contains(&p.width_px));
                assert!((p.w - bird.extent() * units).abs() <= 0.51);
                let scale = p.w / p.width_px as f32;
                assert!((p.x + (p.width_px / 2) as f32 * scale - place.position.x).abs() < 0.001);
                assert!(
                    (p.y + libm::roundf(p.height_px as f32 * GROUND) * scale - place.position.y)
                        .abs()
                        < 0.001
                );
                assert!(p.pixels.as_chunks::<4>().0.iter().any(|px| px[3] > 0));
            }
        }
    }

    #[test]
    fn moving_an_unchanged_pose_skips_the_draw_and_reuses_the_pixels() {
        let id = ChickenId(0);
        let mut image = Image::new(9);
        let bird = Subject::Chicken(id, rig(id).rest_pose().into(), 60.);
        let mut place = Place {
            position: Point { x: -110., y: -80. },
            units: 1.25,
            pixels: 1.,
        };
        image.update(place, bird, PixelOrder::Rgba);
        let allocation = image.pixels.as_ptr();
        let x = image.picture().x;
        // A draw would fill the unused second buffer.
        assert!(image.scratch.is_empty());
        place.position.x += 20.;
        image.update(place, bird, PixelOrder::Rgba);
        assert!(image.scratch.is_empty());
        assert!(!image.changed);
        assert_eq!(image.pixels.as_ptr(), allocation);
        assert_eq!(image.picture().x, x + 20.);
    }

    #[test]
    fn reuses_the_rig_drawing_when_the_pose_changes() {
        let id = ChickenId(1);
        let mut image = Image::new(9);
        let place = Place {
            position: Point::default(),
            units: 1.,
            pixels: 2.,
        };
        let mut pose = rig(id).rest_pose();
        image.update(
            place,
            Subject::Chicken(id, pose.into(), 60.),
            PixelOrder::Rgba,
        );
        let first = image.raster.as_ref().unwrap().1.pixels.as_ptr();
        pose.eyes_open = 0.;
        image.update(
            place,
            Subject::Chicken(id, pose.into(), 60.),
            PixelOrder::Rgba,
        );
        assert!(image.changed);
        assert_eq!(image.raster.as_ref().unwrap().1.pixels.as_ptr(), first);
    }

    #[test]
    fn previews_keep_a_clear_margin_for_a_full_turn() {
        for c in super::super::catalog::CHICKENS.iter() {
            for side in [48, 96, 156] {
                for i in 0..144 {
                    let pixels = preview(c.id, i as f32 / 144., side as u32, PixelOrder::Rgba);
                    for (j, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
                        if j / side == 0
                            || j / side == side - 1
                            || j % side == 0
                            || j % side == side - 1
                        {
                            assert!(pixel[3] < 8, "{} {side} {i} edge {j}", c.name);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod rest_tests;
