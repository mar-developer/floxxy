//! Rounded volumes: what the rig hangs on the skeleton and the drawing fills.

use crate::maths::{Vec3, blend_min, clamp, sqrt, vec3};

/// A ball swept along a line while its size changes from one end to the other,
/// and then, if it is a feather or a comb, pressed thin in one direction.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Volume {
    pub(crate) from: Vec3,
    pub(crate) to: Vec3,
    pub(crate) from_radius: f32,
    pub(crate) to_radius: f32,
    /// The direction it is pressed in, with length one.
    pub(crate) flat: Vec3,
    /// How thick it is that way, as a share of its width. 1 is round.
    pub(crate) thin: f32,
}

impl Volume {
    pub(crate) fn round(from: Vec3, to: Vec3, from_radius: f32, to_radius: f32) -> Self {
        Self {
            from,
            to,
            from_radius,
            to_radius,
            flat: vec3(0.0, 0.0, 1.0),
            thin: 1.0,
        }
    }

    pub(crate) fn ball(at: Vec3, radius: f32) -> Self {
        Self::round(at, at, radius, radius)
    }

    pub(crate) fn pressed(self, flat: Vec3, thin: f32) -> Self {
        Self { flat, thin, ..self }
    }

    /// The same volume moved somewhere else. `turn` must keep lengths.
    pub(crate) fn moved(self, turn: impl Fn(Vec3) -> Vec3, shift: Vec3) -> Self {
        Self {
            from: turn(self.from) + shift,
            to: turn(self.to) + shift,
            flat: turn(self.flat),
            ..self
        }
    }

    /// Whether its numbers are real and small enough to work with. Anything
    /// further out is far past the largest picture.
    pub(crate) fn is_sound(&self) -> bool {
        let (a, b, n) = (self.from, self.to, self.flat);
        [a.x, a.y, a.z, b.x, b.y, b.z, n.x, n.y, n.z]
            .into_iter()
            .chain([self.from_radius, self.to_radius])
            .all(|number| number.abs() <= 1e6)
    }

    /// How far a point is from the surface (negative inside) and the direction
    /// straight out. Ignores pressing, so it is only for round volumes.
    fn distance(&self, p: Vec3) -> (f32, Vec3) {
        let up = vec3(0.0, 0.0, 1.0);
        let axis = self.to - self.from;
        let length = axis.length();
        let q = p - self.from;
        let narrowing = self.from_radius - self.to_radius;
        if length <= narrowing.abs() + 1e-6 {
            let (middle, radius) = if narrowing >= 0.0 {
                (self.from, self.from_radius)
            } else {
                (self.to, self.to_radius)
            };
            let q = p - middle;
            return (q.length() - radius, q.unit_or(up));
        }
        // The side of the volume leans by `lean`, so the ball that touches it
        // nearest to `p` sits a little toward the larger end from the foot of
        // the perpendicular.
        let along = axis * (1.0 / length);
        let lean = narrowing / length;
        let upright = sqrt(1.0 - lean * lean);
        let x = q.dot(along);
        let off = q - along * x;
        let y = off.length();
        let t = clamp((x - y * lean / upright) / length, 0.0, 1.0);
        let middle = self.from + axis * t;
        let radius = self.from_radius - narrowing * t;
        let q = p - middle;
        (q.length() - radius, q.unit_or(up))
    }
}

/// Several round volumes that count as one smooth solid. Wings and cape
/// feathers are laid on it.
pub(crate) struct Solid<'a> {
    pub(crate) volumes: &'a [Volume],
    pub(crate) blend: f32,
}

impl Solid<'_> {
    pub(crate) fn distance(&self, p: Vec3) -> (f32, Vec3) {
        let mut result: Option<(f32, Vec3)> = None;
        for volume in self.volumes {
            let (d, out) = volume.distance(p);
            result = Some(match result {
                None => (d, out),
                Some((before, before_out)) => {
                    let (d, share) = blend_min(before, d, self.blend);
                    (d, before_out.mix(out, share).unit_or(out))
                }
            });
        }
        result.unwrap_or((f32::MAX, vec3(0.0, 0.0, 1.0)))
    }

    /// Moves a point onto the surface, or `clearance` above it. With `pull`
    /// below 1 a point that is further out only comes part of the way in.
    /// Returns the point and the direction straight out of the surface.
    pub(crate) fn lay_on(&self, mut p: Vec3, clearance: f32, pull: f32) -> (Vec3, Vec3) {
        let mut out = vec3(0.0, 0.0, 1.0);
        for _ in 0..3 {
            let (d, direction) = self.distance(p);
            out = direction;
            let gap = d - clearance;
            p = p - out * if gap > 0.0 { gap * pull } else { gap };
        }
        (p, out)
    }
}

/// Which of a breed's colours a part is filled with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Paint {
    Body,
    Cape,
    Wing,
    Flight,
    Tail,
    Comb,
    Face,
    Beak,
    Leg,
    Crest,
    Eye,
    Glint,
    Earlobe,
}

/// One part of a chicken: volumes that share a colour and join smoothly.
///
/// The volumes come in runs. Inside a run they are simply put together, which
/// suits a neck or a feather made of many short lengths. Between runs the
/// crease is filled, which suits a neck meeting a body.
#[derive(Clone, Debug)]
pub(crate) struct Part {
    pub(crate) paint: Paint,
    pub(crate) blend: f32,
    /// Moves the part toward the viewer when deciding what is in front, to
    /// keep thin things such as eyes from sinking into what they lie on.
    pub(crate) nearer: f32,
    pub(crate) volumes: Vec<Volume>,
    /// Where each run ends in `volumes`.
    pub(crate) runs: Vec<usize>,
}

impl Part {
    pub(crate) fn new(paint: Paint, blend: f32) -> Self {
        Self {
            paint,
            blend,
            nearer: 0.0,
            volumes: Vec::new(),
            runs: Vec::new(),
        }
    }

    pub(crate) fn nearer(self, nearer: f32) -> Self {
        Self { nearer, ..self }
    }

    pub(crate) fn run(&mut self, volumes: impl IntoIterator<Item = Volume>) {
        let before = self.volumes.len();
        self.volumes.extend(volumes);
        if self.volumes.len() > before {
            self.runs.push(self.volumes.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maths::min;

    /// The distance by its meaning alone: the least distance to any of very
    /// many balls along the sweep, and the direction from that ball.
    fn by_brute_force(volume: &Volume, p: Vec3) -> (f32, Vec3) {
        let mut best = (f32::MAX, vec3(0.0, 0.0, 1.0));
        for step in 0..=20_000 {
            let t = step as f32 / 20_000.0;
            let gap = p - volume.from.mix(volume.to, t);
            let radius = volume.from_radius + (volume.to_radius - volume.from_radius) * t;
            let distance = gap.length() - radius;
            if distance < best.0 {
                best = (distance, gap.unit_or(best.1));
            }
        }
        best
    }

    fn assert_measures(volume: &Volume, p: Vec3, distance: f32, out: Vec3) {
        let (found, found_out) = volume.distance(p);
        assert!(
            (found - distance).abs() < 1e-4,
            "{found} is not {distance} at {p:?} from {volume:?}"
        );
        assert!(
            (found_out - out).length() < 1e-2,
            "{found_out:?} is not {out:?} at {p:?} from {volume:?}"
        );
    }

    #[test]
    fn points_on_a_leaning_side_are_on_the_surface() {
        // Radii 0.6 and 0.1 a length of 1 apart: the side leans by exactly a
        // half, so its normal is 30 degrees off square. Worked out by hand.
        let upright = 0.866_025_4;
        let on_side = vec3(0.5, 0.35 / upright, 0.0);
        let narrowing = Volume::round(vec3(0.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), 0.6, 0.1);
        let out = vec3(0.5, upright, 0.0);
        assert_measures(&narrowing, on_side, 0.0, out);
        assert_measures(&narrowing, on_side + out * 0.2, 0.2, out);
        assert_measures(&narrowing, on_side - out * 0.05, -0.05, out);

        let widening = Volume::round(vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 0.0), 0.1, 0.6);
        assert_measures(&widening, on_side + out * 0.2, 0.2, out);

        // Past the ends, the end balls take over.
        let ahead = vec3(1.0, 0.0, 0.0);
        assert_measures(&narrowing, vec3(1.4, 0.0, 0.0), 0.3, ahead);
        assert_measures(&narrowing, vec3(-0.9, 0.0, 0.0), 0.3, -ahead);
        assert_measures(&widening, vec3(1.4, 0.0, 0.0), 0.3, ahead);
    }

    #[test]
    fn distances_agree_with_brute_force() {
        let sweeps = [
            Volume::round(vec3(0.1, 0.0, 0.2), vec3(0.6, 0.3, 0.1), 0.3, 0.1),
            Volume::round(vec3(0.1, 0.0, 0.2), vec3(0.6, 0.3, 0.1), 0.05, 0.4),
            Volume::round(vec3(-0.2, 0.1, 0.0), vec3(0.3, 0.1, 0.5), 0.2, 0.2),
            // One end holds the other.
            Volume::round(vec3(0.0, 0.0, 0.0), vec3(0.1, 0.0, 0.1), 0.4, 0.1),
            Volume::round(vec3(0.0, 0.0, 0.0), vec3(0.1, 0.0, 0.1), 0.1, 0.4),
        ];
        for volume in &sweeps {
            for index in 0..60 {
                let [x, y, z] = [index % 5, index / 5 % 4, index / 20].map(|i| i as f32);
                let p = vec3(x * 0.4 - 0.63, y * 0.5 - 0.71, z * 0.6 - 0.58);
                let (distance, out) = by_brute_force(volume, p);
                assert_measures(volume, p, distance, out);
            }
        }
    }

    #[test]
    fn laying_a_point_on_a_solid_puts_it_at_the_clearance() {
        let volumes = [
            Volume::round(vec3(0.0, 0.0, 0.0), vec3(0.4, 0.0, 0.1), 0.2, 0.15),
            Volume::ball(vec3(0.5, 0.0, 0.3), 0.1),
        ];
        let solid = Solid {
            volumes: &volumes,
            blend: 0.1,
        };

        for start in [vec3(0.2, 0.6, 0.3), vec3(0.1, 0.05, 0.02)] {
            let (p, out) = solid.lay_on(start, 0.01, 1.0);
            assert!((solid.distance(p).0 - 0.01).abs() < 2e-3);
            let nearest = volumes
                .iter()
                .map(|volume| by_brute_force(volume, p).0)
                .fold(f32::MAX, min);
            assert!(nearest > 0.0 && nearest < 0.05, "{nearest}");
            assert!((out.length() - 1.0).abs() < 1e-5);
        }
    }
}
