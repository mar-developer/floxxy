//! The fixed set of pictures that must come out the same on every system, and
//! the checksum that stands for each of them.

use floxxy_core::{Drawing, Finish, Pose, Rig, chickens, vec3, walk_in_place};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

const PLAIN: (Finish, &str) = (Finish::Plain, "plain");
const LIGHT: (Finish, &str) = (Finish::LightKeyline, "light");
const DARK: (Finish, &str) = (Finish::DarkLine, "dark");

/// One picture of the set.
#[derive(Clone, Copy)]
pub struct Entry {
    chicken: usize,
    pose: &'static str,
    /// What sets it apart from other pictures of the same pose.
    label: &'static str,
    heading: f32,
    /// The spot on the ground.
    place: [f32; 2],
    points: f32,
    density: f32,
    finish: (Finish, &'static str),
}

/// Every picture of the set. New ones go at the end, so that the list of
/// checksums only grows.
pub fn entries() -> Vec<Entry> {
    // The first breed gets the closest look. The others follow at the end.
    let bodies = 0..3;
    let mut entries = Vec::new();

    // Each body from each heading in each finish, and then a few poses.
    for chicken in bodies.clone() {
        for finish in [PLAIN, LIGHT, DARK] {
            for heading in 0..8 {
                entries.push(eighth(chicken, "rest", heading, finish));
            }
        }
        for (pose, finish) in [("walk", PLAIN), ("fly", LIGHT), ("peck", DARK)] {
            for heading in [1, 6] {
                entries.push(eighth(chicken, pose, heading, finish));
            }
        }
    }

    // What the pictures above leave out: the largest size, screens scaled by a
    // fraction, headings between the eighths, shut eyes, wings part of the way
    // open, a pose between two others, a leg in line with the body, and a screen
    // far to the left of and above the main one.
    for chicken in bodies {
        let far = [-61.37, -48.91];
        for (pose, label, heading, place, points, density, finish) in [
            ("rest", "large", 0.35, [0.0, 0.0], 128.0, 3.0, LIGHT),
            ("fly", "large", 3.9, [0.0, 0.0], 128.0, 3.0, LIGHT),
            ("walk", "scaled", 1.13, [0.07, 0.31], 64.0, 1.25, LIGHT),
            ("rest", "scaled", 2.71, [0.5, -0.2], 48.0, 1.5, DARK),
            ("look", "between", 5.02, [0.0, 0.0], 80.0, 1.75, PLAIN),
            ("blink", "shut", 0.61, [0.0, 0.0], 96.0, 2.0, PLAIN),
            ("blink", "away", 0.7, [0.0, 0.0], 64.0, 1.0, LIGHT),
            ("shrug", "part", 1.9, [0.0, 0.0], 96.0, 2.0, DARK),
            ("shrug", "part", 4.6, [0.0, 0.0], 64.0, 1.5, PLAIN),
            ("mixed", "between", 5.9, [0.2, 0.2], 96.0, 2.0, LIGHT),
            ("aligned", "leg", 0.3, [0.0, 0.0], 96.0, 2.0, PLAIN),
            ("walk", "far", 2.2, far, 128.0, 3.0, LIGHT),
            ("fly", "far", 0.9, far, 96.0, 1.25, DARK),
        ] {
            entries.push(Entry {
                chicken,
                pose,
                label,
                heading,
                place,
                points,
                density,
                finish,
            });
        }
    }

    // The other breeds, in the finish that was chosen: all the way round, and in
    // the poses that move the parts a breed can change.
    for chicken in 3..12 {
        for heading in [0, 2, 3, 5, 6] {
            entries.push(eighth(chicken, "rest", heading, LIGHT));
        }
        for (pose, heading) in [("walk", 1), ("walk", 7), ("fly", 4), ("peck", 3)] {
            entries.push(eighth(chicken, pose, heading, LIGHT));
        }
        entries.push(Entry {
            chicken,
            pose: "mixed",
            label: "between",
            heading: 5.9,
            place: [0.2, 0.2],
            points: 128.0,
            density: 3.0,
            finish: LIGHT,
        });
    }
    entries
}

/// A picture facing some eighths of a turn round. The sizes and densities go
/// round with it.
fn eighth(
    chicken: usize,
    pose: &'static str,
    heading: usize,
    finish: (Finish, &'static str),
) -> Entry {
    Entry {
        chicken,
        pose,
        label: ["0", "1", "2", "3", "4", "5", "6", "7"][heading],
        heading: heading as f32 * FRAC_PI_4,
        place: [0.13 * heading as f32, -0.21],
        points: [48.0, 64.0, 96.0][heading % 3],
        density: [1.0, 2.0, 1.0, 3.0][heading % 4],
        finish,
    }
}

impl Entry {
    /// Such as `ruby-rest-3-light`.
    pub fn name(&self) -> String {
        let chicken = chickens()[self.chicken].name.to_lowercase();
        format!("{chicken}-{}-{}-{}", self.pose, self.label, self.finish.1)
    }

    pub fn draw(&self) -> Drawing {
        let rig = Rig::new(&chickens()[self.chicken]);
        let mut pose = pose(&rig, self.pose);
        pose.heading = self.heading;
        pose.place = self.place;
        let view = rig.view_for_height(self.points, self.density);
        rig.draw(&pose, &view, self.finish.0)
    }
}

fn pose(rig: &Rig, name: &str) -> Pose {
    let h = rig.height();
    let mut pose = rig.rest_pose();
    match name {
        "rest" => {}
        "walk" => pose = walk_in_place(rig, 0.7),
        "fly" => {
            pose.lift = 0.4 * h;
            pose.body.roll = 0.2;
            for wing in &mut pose.wings {
                (wing.open, wing.flap, wing.sweep) = (1.0, 0.4, 0.1);
            }
            pose.tail.spread = 1.4;
            pose.head.beak_open = 1.0;
        }
        "peck" => {
            pose.body.pitch = -0.55;
            pose.head.pitch = -1.05;
            let ground = vec3(0.5 * h, 0.0, 0.0);
            pose.head.place = rig.head_place_for_beak(&pose.head, ground);
            pose.eyes_open = 0.4;
        }
        "look" => {
            pose.head.yaw = 0.9;
            pose.head.roll = 0.25;
            pose.body.yaw = -0.2;
        }
        "blink" => {
            pose.eyes_open = 0.0;
            pose.body.puff = 0.6;
        }
        "shrug" => {
            (pose.wings[0].open, pose.wings[0].flap) = (0.3, 0.2);
            (pose.wings[1].open, pose.wings[1].flap) = (0.65, -0.4);
        }
        "mixed" => pose = walk_in_place(rig, 0.2).mix(&self::pose(rig, "fly"), 0.37),
        "aligned" => {
            // Tipped right up, with one leg straight down along the back and the
            // other straight up in front.
            pose.body.pitch = FRAC_PI_2;
            pose.lift = 0.3 * h;
            let [left, right] = [floxxy_core::Side::Left, floxxy_core::Side::Right]
                .map(|side| rig.leg(&pose, side).hip);
            let reach = rig.leg_lengths().1;
            pose.feet[0].place = left + vec3(0.0, 0.0, -reach);
            pose.feet[1].place = right + vec3(0.0, 0.0, reach);
        }
        _ => panic!("there is no pose called {name}"),
    }
    pose
}

/// A checksum of a drawing's size, place and every byte of its pixels
/// (64-bit FNV-1a).
pub fn checksum(drawing: &Drawing) -> u64 {
    let [x, y] = drawing.origin;
    let numbers = [drawing.width as i32, drawing.height as i32, x, y];
    let numbers = numbers.into_iter().flat_map(i32::to_le_bytes);
    numbers
        .chain(drawing.pixels.iter().copied())
        .fold(0xcbf2_9ce4_8422_2325, |sum, byte| {
            (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// The whole set as text, one picture to a line, as in `checksums.txt`.
pub fn list() -> String {
    entries()
        .iter()
        .map(|entry| format!("{} {:016x}\n", entry.name(), checksum(&entry.draw())))
        .collect()
}
