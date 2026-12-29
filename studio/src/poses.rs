//! Sample poses, to check that the rig can hold what the behaviours will need.
//! They are single moments for looking at, not the behaviours themselves.

use floxxy_core::{Pose, Rig, vec3, walk_in_place};

pub const NAMES: [&str; 16] = [
    "rest", "walk", "run", "peck", "scratch", "look", "forage", "settle", "sleep", "startle",
    "takeoff", "fly", "glide", "land", "crow", "tug",
];

/// Makes a sample pose by name.
pub fn pose(rig: &Rig, name: &str) -> Option<Pose> {
    let h = rig.height();
    let (upper, lower) = rig.leg_lengths();
    let leg = upper + lower;
    let mut pose = rig.rest_pose();
    let rest = pose;
    let both_wings = |pose: &mut Pose, open: f32, flap: f32, sweep: f32| {
        for wing in &mut pose.wings {
            (wing.open, wing.flap, wing.sweep) = (open, flap, sweep);
        }
    };
    // Tips the beak to a spot on the ground this far ahead of the feet.
    let beak_down = |pose: &mut Pose, ahead: f32, tip: f32| {
        pose.head.pitch = tip;
        pose.head.place = rig.head_place_for_beak(&pose.head, vec3(ahead, 0.0, 0.0));
    };
    // Sitting on its feet.
    let tuck_feet = |pose: &mut Pose| {
        for foot in &mut pose.feet {
            foot.place.x -= 0.06 * h;
            foot.place.y *= 0.5;
            foot.curl = 1.0;
        }
    };
    match name {
        "rest" => {}
        "walk" => pose = walk_in_place(rig, 0.12),
        "run" => {
            pose = walk_in_place(rig, 0.1);
            pose.body.pitch = -0.2;
            pose.head.place = pose.head.place + vec3(0.1 * h, 0.0, -0.06 * h);
            pose.feet[0].place.x *= 1.3;
            pose.feet[1].place.x *= 1.3;
            both_wings(&mut pose, 0.75, 0.5, -0.3);
            pose.tail.lift = -0.15;
        }
        "peck" => {
            pose.body.pitch = -0.55;
            pose.body.shift = vec3(0.0, 0.0, -0.04 * h);
            beak_down(&mut pose, 0.52 * h, -1.05);
        }
        "scratch" => {
            pose.body.pitch = -0.18;
            pose.body.shift = vec3(0.02 * h, -0.04 * h, 0.0);
            pose.head.place = pose.head.place + vec3(0.08 * h, 0.0, -0.12 * h);
            pose.head.pitch = -0.5;
            pose.feet[0].place = vec3(-0.42 * leg, rest.feet[0].place.y, 0.22 * leg);
            pose.feet[0].pitch = -0.9;
            pose.feet[0].curl = 0.4;
        }
        "look" => {
            pose.head.yaw = 0.9;
            pose.head.roll = 0.25;
            pose.head.place.z += 0.03 * h;
        }
        "forage" => {
            pose.body.pitch = -0.4;
            beak_down(&mut pose, 0.56 * h, -0.8);
            pose.head.place = pose.head.place + vec3(0.0, 0.05 * h, 0.08 * h);
            pose.head.yaw = 0.35;
        }
        "settle" => {
            pose.body.shift.z = -0.62 * leg;
            pose.body.puff = 0.7;
            pose.head.place = pose.head.place + vec3(-0.04 * h, 0.0, -0.75 * leg);
            pose.eyes_open = 0.55;
            pose.tail.lift = -0.2;
            tuck_feet(&mut pose);
        }
        "sleep" => {
            pose.body.shift.z = -0.66 * leg;
            pose.body.puff = 1.0;
            // Turned right round, with the beak in the feathers of the back.
            pose.head.place = vec3(0.03 * h, 0.1 * h, 0.0);
            pose.head.place.z = 0.59 * h - 0.55 * leg + 0.1 * h;
            pose.head.yaw = 2.6;
            pose.head.pitch = -0.35;
            pose.eyes_open = 0.0;
            pose.tail.lift = -0.35;
            tuck_feet(&mut pose);
        }
        "startle" => {
            pose.lift = 0.12 * h;
            pose.body.pitch = 0.25;
            pose.body.puff = 1.0;
            pose.head.place = pose.head.place + vec3(-0.05 * h, 0.0, 0.08 * h);
            pose.head.beak_open = 1.0;
            both_wings(&mut pose, 1.0, 0.7, 0.1);
            pose.feet[0].place.x += 0.12 * h;
            pose.feet[1].place.x -= 0.1 * h;
            pose.feet[1].curl = 0.6;
            pose.tail.spread = 1.5;
        }
        "takeoff" | "fly" | "glide" => {
            pose.lift = if name == "takeoff" { 0.25 * h } else { 0.5 * h };
            pose.body.pitch = if name == "takeoff" { 0.3 } else { -0.05 };
            pose.head.place = pose.head.place + vec3(0.12 * h, 0.0, -0.14 * h);
            let flap = match name {
                "takeoff" => 0.9,
                "fly" => -0.5,
                _ => 0.15,
            };
            both_wings(&mut pose, 1.0, flap, 0.1);
            for foot in &mut pose.feet {
                foot.place.x = -0.6 * leg;
                foot.place.z = 0.35 * leg;
                foot.pitch = -0.9;
                foot.curl = 1.0;
            }
            pose.tail.lift = -0.35;
            pose.tail.spread = 1.4;
        }
        "land" => {
            pose.lift = 0.08 * h;
            pose.body.pitch = 0.45;
            both_wings(&mut pose, 1.0, 0.45, 0.35);
            for foot in &mut pose.feet {
                foot.place.x += 0.28 * leg;
                foot.pitch = 0.3;
            }
            pose.tail.spread = 1.5;
            pose.tail.lift = -0.4;
        }
        "crow" => {
            pose.body.pitch = 0.32;
            pose.body.shift.z = 0.02 * h;
            pose.head.place = pose.head.place + vec3(0.0, 0.0, 0.1 * h);
            pose.head.pitch = 0.75;
            pose.head.beak_open = 1.0;
            pose.eyes_open = 0.0;
        }
        "tug" => {
            pose.body.pitch = 0.1;
            pose.body.shift = vec3(-0.06 * h, 0.0, -0.05 * h);
            pose.head.pitch = -0.1;
            pose.head.place = pose.head.place + vec3(0.24 * h, 0.0, -0.1 * h);
            pose.feet[0].place.x += 0.16 * h;
            pose.feet[1].place.x += 0.1 * h;
            both_wings(&mut pose, 0.45, 0.3, -0.2);
        }
        _ => return None,
    }
    Some(pose)
}
