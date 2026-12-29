//! Walking on the spot, so a turnaround shows the legs moving.

use crate::maths::{PI, cos, ease, max, mix, sin, vec3};
use crate::pose::{Pose, Side};
use crate::rig::Rig;

/// How much of each step the foot spends on the ground.
const PLANTED: f32 = 0.6;

/// The pose at one moment of a walk on the spot. `phase` goes from 0 to 1 over
/// two steps, one with each foot, and then repeats.
pub fn walk_in_place(rig: &Rig, phase: f32) -> Pose {
    let mut pose = rig.rest_pose();
    let (upper, lower) = rig.leg_lengths();
    let stride = (upper + lower) * 0.56;
    let step = (upper + lower) * 0.24;

    for (side, offset) in [(Side::Left, 0.0), (Side::Right, 0.5)] {
        let foot = &mut pose.feet[side as usize];
        let t = fraction(phase + offset);
        if t < PLANTED {
            // On the ground, sliding back at a steady pace under the body.
            foot.place.x += stride * mix(0.5, -0.5, t / PLANTED);
        } else {
            // In the air, swinging forward with the toes gathered.
            let swing = (t - PLANTED) / (1.0 - PLANTED);
            let arc = sin(swing * PI);
            foot.place.x += stride * mix(-0.5, 0.5, ease(swing));
            foot.place.z = step * arc;
            foot.pitch = -0.7 * sin(swing * PI) * (1.0 - swing) - 0.1 * arc;
            foot.curl = arc;
        }
    }

    // The body dips as the weight lands, twice in each cycle, and leans over
    // the foot that carries it.
    let beat = 4.0 * PI * phase;
    let sway = sin(2.0 * PI * phase);
    let size = upper + lower;
    let dip = 0.035 * cos(beat + 0.6) - 0.05;
    pose.body.shift = vec3(0.0, 0.03 * size * sway, size * dip);
    pose.body.roll = -0.035 * sway;
    pose.body.pitch = 0.02 * sin(beat);
    pose.tail.lift = 0.05 * sin(beat + 0.8);

    // A chicken holds its head still while its body moves on, then darts it
    // forward. Seen from the body, the head drifts back and then jumps ahead.
    let t = fraction(phase * 2.0 + 0.1);
    let along = if t < 0.65 {
        mix(0.5, -0.5, t / 0.65)
    } else {
        mix(-0.5, 0.5, ease((t - 0.65) / 0.35))
    };
    let reach = rig.height() * 0.075;
    pose.head.place.x += reach * along;
    pose.head.place.z -= 0.25 * reach * max(along, 0.0);
    pose
}

fn fraction(x: f32) -> f32 {
    x - x.floor()
}
