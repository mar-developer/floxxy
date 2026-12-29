use super::*;
use crate::chickens::{Body, Sizes, chickens};
use crate::walk::walk_in_place;

fn rigs() -> Vec<Rig> {
    chickens().iter().map(Rig::new).collect()
}

/// Plain made-up numbers from -1 to 1, the same on every run.
struct Dice(u32);

impl Dice {
    fn roll(&mut self, size: f32) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.0 >> 16) as f32 / 32_768.0 - 1.0) * size
    }

    fn spot(&mut self, size: f32) -> Vec3 {
        vec3(self.roll(size), self.roll(size), self.roll(size))
    }
}

/// A pose with every number thrown about, much further than any behaviour
/// would.
fn wild_pose(rig: &Rig, dice: &mut Dice) -> Pose {
    let mut pose = rig.rest_pose();
    pose.place = [dice.roll(3.0), dice.roll(3.0)];
    pose.heading = dice.roll(20.0);
    pose.lift = dice.roll(1.0).abs();
    pose.body = BodyPose {
        shift: dice.spot(0.5),
        pitch: dice.roll(3.0),
        roll: dice.roll(3.0),
        yaw: dice.roll(3.0),
        puff: dice.roll(2.0),
    };
    pose.head.place = pose.head.place + dice.spot(1.0);
    pose.head.yaw = dice.roll(4.0);
    pose.head.pitch = dice.roll(4.0);
    pose.head.roll = dice.roll(4.0);
    pose.head.beak_open = dice.roll(2.0);
    for wing in &mut pose.wings {
        wing.open = dice.roll(2.0);
        wing.flap = dice.roll(3.0);
        wing.sweep = dice.roll(3.0);
    }
    for foot in &mut pose.feet {
        foot.place = foot.place + dice.spot(1.0);
        foot.yaw = dice.roll(4.0);
        foot.pitch = dice.roll(4.0);
        foot.curl = dice.roll(2.0);
    }
    pose.tail = TailPose {
        lift: dice.roll(3.0),
        spread: dice.roll(3.0),
        swing: dice.roll(3.0),
    };
    pose.eyes_open = dice.roll(2.0);
    pose
}

fn assert_near(a: f32, b: f32, what: &str) {
    assert!((a - b).abs() < 2e-5, "{what}: {a} is not {b}");
}

fn assert_bones_hold(rig: &Rig, pose: &Pose) {
    let (upper, lower) = rig.leg_lengths();
    let name = &rig.chicken().name;
    for side in [Side::Left, Side::Right] {
        let joints = rig.leg(pose, side);
        let thigh = (joints.hock - joints.hip).length();
        let shank = (joints.foot - joints.hock).length();
        assert_near(thigh, upper, &format!("{name}'s upper {side:?} leg"));
        assert_near(shank, lower, &format!("{name}'s lower {side:?} leg"));
    }
}

#[test]
fn feet_land_where_they_are_asked_to() {
    for rig in rigs() {
        let (upper, lower) = rig.leg_lengths();
        let reach = upper + lower;
        for x in -4..=4 {
            for y in -2..=2 {
                for z in 0..=2 {
                    let mut pose = rig.rest_pose();
                    let step = vec3(x as f32, y as f32, z as f32) * (0.1 * reach);
                    for foot in &mut pose.feet {
                        foot.place = foot.place + step;
                    }
                    for side in [Side::Left, Side::Right] {
                        let asked = pose.feet[side as usize].place;
                        let joints = rig.leg(&pose, side);
                        if (asked - joints.hip).length() <= reach {
                            assert_eq!(joints.foot, asked, "{}", rig.chicken().name);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn feet_stay_on_the_ground_through_a_walk() {
    for rig in rigs() {
        for moment in 0..40 {
            let pose = walk_in_place(&rig, moment as f32 / 40.0);
            for side in [Side::Left, Side::Right] {
                let asked = pose.feet[side as usize].place;
                let foot = rig.leg(&pose, side).foot;
                assert_eq!(foot, asked, "{} at {moment}", rig.chicken().name);
                assert!(foot.z >= 0.0);
            }
            assert_bones_hold(&rig, &pose);
        }
    }
}

#[test]
fn legs_keep_their_lengths_in_any_pose() {
    let mut dice = Dice(7);
    for rig in rigs() {
        assert_bones_hold(&rig, &rig.rest_pose());
        for _ in 0..500 {
            assert_bones_hold(&rig, &wild_pose(&rig, &mut dice));
        }
        // Straight up into the hip, where a leg has no direction to go.
        let mut pose = rig.rest_pose();
        pose.feet[0].place = rig.leg(&pose, Side::Left).hip;
        assert_bones_hold(&rig, &pose);
    }
}

/// Checks that both bones keep their lengths, and that the foot is on target if
/// it can be, or else as near to it as the bones allow.
fn assert_leg_holds(target: Vec3, [thigh, shank]: [f32; 2], body: &Turn) -> LegJoints {
    let hip = vec3(0.1, -0.2, 0.4);
    let joints = bend_leg(hip, hip + target, [thigh, shank], body);
    let what = format!("{target:?} with bones {thigh} and {shank}: {joints:?}");
    let upper = (joints.hock - hip).length();
    let lower = (joints.foot - joints.hock).length();
    assert!((upper - thigh).abs() < 2e-5, "upper is {upper}, {what}");
    assert!((lower - shank).abs() < 2e-5, "lower is {lower}, {what}");

    let asked = target.length();
    let reached = (joints.foot - hip).length();
    let nearest = clamp(asked, (thigh - shank).abs(), thigh + shank);
    assert!(
        (reached - nearest).abs() < 1e-6,
        "reaches {reached}, {what}"
    );
    joints
}

const BONES: [[f32; 2]; 6] = [
    [0.135, 0.195],
    [0.2, 0.1],
    [0.15, 0.15],
    [0.0, 0.2],
    [0.2, 0.0],
    [0.0, 0.0],
];

#[test]
fn legs_hold_when_they_line_up_with_the_body() {
    let bodies = [
        Turn::new(0.0, 0.0, 0.0),
        Turn::new(0.0, PI / 2.0, 0.0),
        Turn::new(0.0, -PI / 2.0, 0.0),
        Turn::new(0.4, 0.9, -0.3),
    ];
    for body in &bodies {
        let axes = [body.forward, body.left, body.up, UP];
        for axis in axes.into_iter().flat_map(|axis| [axis, -axis]) {
            for bones in BONES {
                let reach = bones[0] + bones[1];
                for share in [0.3, 0.6, 0.95] {
                    // Right on the axis, and ever so slightly off it.
                    for off in [0.0, 1e-7, 1e-5, 1e-4, 1e-3, 1e-2] {
                        let target = axis + body.left * off + body.up * (off * 0.7);
                        assert_leg_holds(target * (share * reach), bones, body);
                    }
                }
            }
        }
    }
}

#[test]
fn legs_hold_at_both_ends_of_their_reach() {
    let body = Turn::new(0.0, 0.2, 0.0);
    for direction in [vec3(0.0, 0.0, -1.0), vec3(0.6, 0.0, -0.8), BACK] {
        for bones in BONES {
            let shortest = (bones[0] - bones[1]).abs();
            for end in [shortest, bones[0] + bones[1]] {
                for off in [-1e-2, -1e-4, -5e-5, -1e-6, 0.0, 1e-6, 5e-5, 1e-4, 1e-2] {
                    let asked = max(end + off, 0.0);
                    assert_leg_holds(direction * asked, bones, &body);
                }
            }
        }
    }

    // Just inside the shortest reach there is still nothing to correct.
    let hip = vec3(0.0, 0.0, 0.4);
    let target = hip + DOWN * (0.06 + 5e-5);
    let joints = bend_leg(hip, target, [0.135, 0.195], &body);
    assert_eq!(joints.foot, target);
}

#[test]
fn a_leg_along_the_body_bends_the_way_it_would_swing() {
    let body = Turn::new(0.0, 0.0, 0.0);
    let behind = assert_leg_holds(BACK * 0.2, [0.135, 0.195], &body);
    let ahead = assert_leg_holds(BACK * -0.2, [0.135, 0.195], &body);

    assert!(behind.hock.z > behind.hip.z);
    assert!(ahead.hock.z < ahead.hip.z);
}

#[test]
fn a_leg_straight_behind_a_tipped_body_keeps_its_bones() {
    for rig in rigs() {
        let mut pose = rig.rest_pose();
        pose.body.pitch = PI / 2.0;
        let hip = rig.leg(&pose, Side::Left).hip;
        pose.feet[0].place = hip - UP * rig.leg_lengths().1;
        assert_bones_hold(&rig, &pose);
    }
}

#[test]
fn hocks_bend_backward() {
    for rig in rigs() {
        for moment in 0..20 {
            let pose = walk_in_place(&rig, moment as f32 / 20.0);
            for side in [Side::Left, Side::Right] {
                let joints = rig.leg(&pose, side);
                let gap = joints.foot - joints.hip;
                let along = (joints.hock - joints.hip).dot(gap) / gap.dot(gap);
                let straight = joints.hip.mix(joints.foot, along);
                assert!(joints.hock.x <= straight.x + 1e-5);
            }
        }
    }
}

#[test]
fn every_number_is_real_in_any_pose() {
    let mut dice = Dice(11);
    for rig in rigs() {
        for _ in 0..200 {
            let pose = wild_pose(&rig, &mut dice);
            assert!(rig.head_place(&pose).is_finite());
            let shade = rig.shade(&pose);
            let parts = rig.parts(&pose);
            let volumes = parts.iter().flat_map(|part| &part.volumes);
            for volume in volumes.chain(&shade) {
                let real = volume.from.is_finite()
                    && volume.to.is_finite()
                    && volume.flat.is_finite()
                    && volume.from_radius.is_finite()
                    && volume.to_radius.is_finite();
                assert!(real, "{}: {volume:?} in {pose:?}", rig.chicken().name);
            }
        }
    }
}

#[test]
fn wild_poses_can_be_drawn() {
    let mut dice = Dice(13);
    for rig in rigs() {
        let view = rig.view_for_height(48.0, 1.0);
        for _ in 0..12 {
            let drawing = rig.draw(&wild_pose(&rig, &mut dice), &view, Finish::LightKeyline);
            assert_eq!(
                drawing.pixels.len(),
                drawing.width * drawing.height * 4,
                "{}",
                rig.chicken().name
            );
        }
    }
}

/// Every number in a pose, to spoil one at a time.
fn numbers(pose: &mut Pose) -> Vec<&mut f32> {
    let mut all = Vec::new();
    all.extend(&mut pose.place);
    all.extend([&mut pose.heading, &mut pose.lift, &mut pose.eyes_open]);
    let body = &mut pose.body;
    all.extend([&mut body.pitch, &mut body.roll, &mut body.yaw]);
    all.extend([&mut body.puff, &mut body.shift.x, &mut body.shift.y]);
    all.push(&mut body.shift.z);
    let head = &mut pose.head;
    all.extend([&mut head.place.x, &mut head.place.y, &mut head.place.z]);
    all.extend([&mut head.yaw, &mut head.pitch, &mut head.roll]);
    all.push(&mut head.beak_open);
    for wing in &mut pose.wings {
        all.extend([&mut wing.open, &mut wing.flap, &mut wing.sweep]);
    }
    for foot in &mut pose.feet {
        all.extend([&mut foot.place.x, &mut foot.place.y, &mut foot.place.z]);
        all.extend([&mut foot.yaw, &mut foot.pitch, &mut foot.curl]);
    }
    let tail = &mut pose.tail;
    all.extend([&mut tail.lift, &mut tail.spread, &mut tail.swing]);
    all
}

fn assert_whole(drawing: &Drawing) {
    let bytes = drawing.width * drawing.height * 4;
    assert_eq!(drawing.pixels.len(), bytes);
    assert!(bytes <= 4 << 22);
    if drawing.is_empty() {
        assert_eq!(*drawing, Drawing::default());
    }
}

#[test]
fn a_pose_with_a_number_missing_draws_nothing() {
    let rig = &rigs()[0];
    let view = rig.view_for_height(48.0, 1.0);
    let count = numbers(&mut rig.rest_pose()).len();
    assert_eq!(count, 40);
    for index in 0..count {
        for wrong in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut pose = rig.rest_pose();
            *numbers(&mut pose)[index] = wrong;
            let drawing = rig.draw(&pose, &view, Finish::LightKeyline);
            assert_eq!(drawing, Drawing::default(), "number {index} is {wrong}");
        }
    }
}

#[test]
fn a_pose_with_a_huge_number_draws_something_or_nothing() {
    let rig = &rigs()[0];
    let view = rig.view_for_height(16.0, 1.0);
    for index in 0..40 {
        for huge in [1e4, 1e7, 1e12, 1e25, f32::MAX] {
            for huge in [huge, -huge] {
                let mut pose = rig.rest_pose();
                *numbers(&mut pose)[index] = huge;
                assert_whole(&rig.draw(&pose, &view, Finish::LightKeyline));
            }
        }
    }
    let mut pose = rig.rest_pose();
    pose.lift = 1e7;
    assert!(rig.draw(&pose, &view, Finish::Plain).is_empty());
}

#[test]
fn a_view_of_no_sensible_size_draws_nothing() {
    for rig in rigs() {
        let pose = rig.rest_pose();
        for wrong in [
            0.0,
            -0.0,
            -64.0,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            1e-30,
            1e5,
            1e12,
            f32::MAX,
        ] {
            for (points, density) in [(wrong, 1.0), (64.0, wrong), (wrong, wrong)] {
                let view = rig.view_for_height(points, density);
                let drawing = rig.draw(&pose, &view, Finish::DarkLine);
                assert_eq!(drawing, Drawing::default(), "{points} at {density}");
            }
        }
        let view = rig.view_for_height(128.0, 3.0);
        assert!(!rig.draw(&pose, &view, Finish::DarkLine).is_empty());
    }
}

#[test]
fn a_used_scratch_leaves_no_trace() {
    let mut scratch = Scratch::default();
    let mut drawing = Drawing::default();
    let mut dice = Dice(11);
    for round in 0..4 {
        for rig in rigs() {
            // Large, then small, then nothing at all, then the next chicken.
            for (points, density) in [(128.0, 2.0), (31.0, 1.25), (0.0, 1.0)] {
                let mut pose = wild_pose(&rig, &mut dice);
                pose.heading = round as f32;
                let view = rig.view_for_height(points, density);
                let finish = Finish::ALL[round % 3];
                rig.draw_into(&pose, &view, finish, &mut scratch, &mut drawing);
                assert_eq!(drawing.is_empty(), points == 0.0);
                assert!(drawing == rig.draw(&pose, &view, finish), "{points} points");
            }
        }
    }
}

#[test]
fn the_beak_reaches_the_ground() {
    for rig in rigs() {
        let h = rig.height();
        let mut pose = rig.rest_pose();
        pose.body.pitch = -0.55;
        pose.head.pitch = -1.05;
        let grain = vec3(0.5 * h, 0.0, 0.0);
        pose.head.place = rig.head_place_for_beak(&pose.head, grain);

        let gap = (rig.head_place(&pose) - pose.head.place).length();
        assert!(gap < 1e-4, "{} is {gap} short", rig.chicken().name);
    }
}

/// Where the top half of the beak really ends, as it is drawn.
fn drawn_tip(rig: &Rig, pose: &Pose) -> Vec3 {
    let parts = rig.parts(pose);
    let beak = parts.iter().find(|part| part.paint == Paint::Beak).unwrap();
    beak.volumes[0].to
}

#[test]
fn the_beak_touches_its_target_however_it_is_held() {
    for rig in rigs() {
        let name = &rig.chicken().name;
        for open in [0.0, 0.3, 1.0, 1.7] {
            for yaw in [-1.2, 0.0, 0.8] {
                for pitch in [-1.05, 0.0, 0.6] {
                    for roll in [-0.7, 0.0, 0.9] {
                        let mut pose = rig.rest_pose();
                        pose.body.pitch = -0.3;
                        let head = &mut pose.head;
                        (head.yaw, head.pitch, head.roll) = (yaw, pitch, roll);
                        head.beak_open = open;
                        let resting = drawn_tip(&rig, &pose);

                        // A little off from where it is, so well in reach.
                        let target = resting + vec3(-0.03, 0.02, -0.04) * rig.height();
                        pose.head.place = rig.head_place_for_beak(&pose.head, target);
                        let gap = (drawn_tip(&rig, &pose) - target).length();
                        assert!(gap < 1e-5, "{name} open {open}: {gap}");

                        // Too far away, so the neck stops it.
                        let target = vec3(9.0, 3.0, 2.0);
                        pose.head.place = rig.head_place_for_beak(&pose.head, target);
                        let base = rig.trunk(&pose).place(rig.chicken.shape.neck.base);
                        let reach = (rig.head_place(&pose) - base).length();
                        assert_near(reach, rig.chicken.shape.neck.reach, "neck");
                    }
                }
            }
        }
    }
}

#[test]
fn the_neck_only_reaches_so_far() {
    for rig in rigs() {
        let mut pose = rig.rest_pose();
        let base = rig.chicken.shape.neck.base;
        pose.head.place = vec3(9.0, 3.0, 2.0);

        let reach = (rig.head_place(&pose) - base).length();
        assert_near(reach, rig.chicken.shape.neck.reach, "neck");
    }
}

#[test]
fn a_breed_can_change_the_size_of_every_part() {
    let mut hen = chickens()
        .into_iter()
        .find(|chicken| chicken.body == Body::Hen)
        .unwrap();
    let count = |chicken: &Chicken, paint: Paint| {
        let rig = Rig::new(chicken);
        let parts = rig.parts(&rig.rest_pose());
        let of = parts.iter().filter(|part| part.paint == paint);
        of.map(|part| part.volumes.len()).sum::<usize>()
    };
    let bare_legs = count(&hen, Paint::Body);
    assert_eq!(count(&hen, Paint::Crest), 0);

    hen.sizes = Sizes {
        comb: 0.0,
        wattles: 0.0,
        fluff: 1.0,
        crest: 1.0,
        leg_feathers: 1.0,
        ..Sizes::default()
    };
    assert_eq!(count(&hen, Paint::Comb), 0);
    assert!(count(&hen, Paint::Crest) > 0);
    assert!(count(&hen, Paint::Body) > bare_legs);

    // What only some breeds have, and none has unless it asks.
    let before = Sizes::default();
    hen.sizes = before.clone();
    let combs = count(&hen, Paint::Comb);
    assert_eq!(count(&hen, Paint::Earlobe), 0);
    for (sizes, paint, more) in [
        (
            Sizes {
                earlobes: 1.0,
                ..before.clone()
            },
            Paint::Earlobe,
            2,
        ),
        (
            Sizes {
                comb_flop: 90.0,
                ..before.clone()
            },
            Paint::Comb,
            combs + 1,
        ),
        (
            Sizes {
                comb: 0.0,
                wattles: 0.0,
                walnut: 1.0,
                ..before.clone()
            },
            Paint::Comb,
            3,
        ),
        (
            Sizes {
                tail: 0.0,
                cushion: 1.0,
                ..before.clone()
            },
            Paint::Tail,
            13,
        ),
        (
            Sizes {
                crest: 1.0,
                crest_sweep: 1.0,
                ..before.clone()
            },
            Paint::Crest,
            26,
        ),
        (
            Sizes {
                cape: 0.0,
                muff: 1.0,
                ..before.clone()
            },
            Paint::Cape,
            5,
        ),
        (
            Sizes {
                cape: 0.0,
                bib: 1.0,
                ..before.clone()
            },
            Paint::Cape,
            3,
        ),
    ] {
        hen.sizes = sizes;
        assert!(count(&hen, paint) >= more, "{paint:?}");
    }
}

#[test]
fn a_chicken_with_no_comb_is_still_drawn() {
    for mut chicken in chickens() {
        // The files cannot ask for this, and it must not matter if they did.
        for (comb, comb_flop) in [(0.0, 0.0), (0.0, 105.0), (1e-40, 105.0)] {
            chicken.sizes.comb = comb;
            chicken.sizes.comb_flop = comb_flop;
            let rig = Rig::new(&chicken);
            let view = rig.view_for_height(48.0, 1.0);
            let drawing = rig.draw(&rig.rest_pose(), &view, Finish::LightKeyline);
            assert!(!drawing.is_empty(), "{} with {comb}", chicken.name);
        }
    }
}
