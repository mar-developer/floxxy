//! The view: from above at a fixed tilt, with no perspective.

use crate::maths::{Vec3, vec3};

/// Sine and cosine of the tilt, which is 33 degrees down from level. Written
/// out so that every system starts from the very same numbers.
pub(crate) const TILT_SIN: f32 = 0.544_639;
pub(crate) const TILT_COS: f32 = 0.838_670_6;

/// Fewer or more pixels to a rig unit than this draw nothing. A hen of 128
/// points on a 3x screen has about 460.
const SCALES: std::ops::RangeInclusive<f32> = 0.01..=65_536.0;

/// How rig units turn into points, and points into pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Points to one rig unit. See [`crate::Rig::view_for_height`].
    pub points_per_unit: f32,
    /// Pixels to one point: 1, 2 or 3 on most screens, 1.25 or 1.5 on some.
    pub density: f32,
}

impl View {
    /// Where a point in the world shows up on the desktop, in points from the
    /// spot that shows the world's origin, with y pointing down.
    pub fn to_desktop(&self, p: Vec3) -> [f32; 2] {
        [
            p.x * self.points_per_unit,
            (p.y * TILT_SIN - p.z * TILT_COS) * self.points_per_unit,
        ]
    }

    /// The spot on the ground that shows up at a place on the desktop. The
    /// opposite of [`View::to_desktop`] for a point with no height. If the view
    /// has no size, that is the world's origin.
    pub fn to_ground(&self, desktop: [f32; 2]) -> Vec3 {
        if !(self.points_per_unit.is_normal() && self.points_per_unit > 0.0) {
            return Vec3::default();
        }
        vec3(
            desktop[0] / self.points_per_unit,
            desktop[1] / (self.points_per_unit * TILT_SIN),
            0.0,
        )
    }

    /// Pixels to one rig unit, or `None` if nothing can be drawn at that size.
    pub(crate) fn scale(&self) -> Option<f32> {
        let scale = self.points_per_unit * self.density;
        let real = self.points_per_unit > 0.0 && self.density > 0.0;
        (real && self.density.is_finite() && SCALES.contains(&scale)).then_some(scale)
    }
}

/// Turns a world direction into view directions: right, down the screen, and
/// toward the viewer.
#[inline]
pub(crate) fn seen(p: Vec3) -> Vec3 {
    vec3(
        p.x,
        p.y * TILT_SIN - p.z * TILT_COS,
        p.y * TILT_COS + p.z * TILT_SIN,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tilt_is_a_real_angle() {
        assert!((TILT_SIN * TILT_SIN + TILT_COS * TILT_COS - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_view_with_no_size_has_no_scale() {
        let bad = [0.0, -0.0, -80.0, f32::NAN, f32::INFINITY, 1e-40, 1e30];
        for (points_per_unit, density) in bad
            .into_iter()
            .flat_map(|bad| [(bad, 1.0), (80.0, bad), (bad, bad)])
        {
            let view = View {
                points_per_unit,
                density,
            };
            assert_eq!(view.scale(), None, "{view:?}");
            assert!(
                points_per_unit > 1.0 || view.to_ground([12.0, 9.0]) == Vec3::default(),
                "{view:?}"
            );
        }
    }

    #[test]
    fn ground_and_desktop_undo_each_other() {
        let view = View {
            points_per_unit: 80.0,
            density: 2.0,
        };
        let spot = view.to_ground([123.0, -45.0]);
        let back = view.to_desktop(spot);

        assert_eq!(spot.z, 0.0);
        assert!((back[0] - 123.0).abs() < 1e-3 && (back[1] + 45.0).abs() < 1e-3);
    }
}
