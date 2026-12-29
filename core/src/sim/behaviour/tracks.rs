//! Test the ground tracks and solved poses without paying for a raster per sample.
use super::*;
use crate::sim::{catalog::rig, gestures::Gestures};
use crate::{Buttons, Rect, Screen, Vec3};
fn screen(x: f32, y: f32, w: f32, h: f32, units: f32) -> Screen {
    Screen {
        frame: Rect { x, y, w, h },
        units_per_point: units,
        pixels_per_unit: 1.,
    }
}

fn tick(b: &mut Bird, g: &mut Gestures, input: &Input, size: f32) {
    let units = Desktop(input.screens).place(input.pointer).units;
    b.advance(input, &g.sample(input, units), size, &mut VecDeque::new());
}

#[test]
fn crossing_an_uneven_edge_is_a_short_step() {
    for screens in [
        [
            screen(-1440., -900., 1440., 900., 1.),
            screen(0., -1440., 2560., 1440., 1.),
        ],
        [
            screen(-1920., -200., 1920., 1080., 1.25),
            screen(0., -750., 2560., 1440., 1.5),
        ],
        [
            screen(-600., -900., 1200., 900., 1.5),
            screen(-1500., 0., 2560., 1440., 1.25),
        ],
    ] {
        let mut largest = 0.;
        for i in 0..2000 {
            let spot = |s: Screen, n: usize| {
                let r = s.frame;
                Point {
                    x: r.x + r.w * ((n * 733 % 997) as f32 / 997.),
                    y: r.y + r.h * ((n * 79 % 991) as f32 / 991.),
                }
            };
            let from = spot(screens[i % 2], i + 7);
            let target = spot(screens[1 - i % 2], i + 23);
            let mut b = Bird::new(1, ChickenId(0), 0, from, from);
            let mut g = Gestures::default();
            let sample = Input {
                screens: &screens,
                dt: 1. / 60.,
                pointer: target,
                ..Input::default()
            };
            for _ in 0..390 {
                let old = b.pose.position;
                tick(&mut b, &mut g, &sample, MEDIUM);
                let step = old.minus(b.pose.position).length() / Desktop(&screens).place(old).units;
                largest = max(largest, step);
                assert!(
                    step < 19.2,
                    "{i} {from:?} {target:?} {old:?} {:?} step {step}",
                    b.pose
                );
                if b.pose.behaviour == Peck {
                    break;
                }
            }
            assert_eq!(
                b.pose.behaviour, Peck,
                "{i} {from:?} {target:?} {:?}",
                b.pose
            );
        }
        println!("2000 staggered crossings, peak {largest:.3} pt");
    }
}

#[test]
fn walking_out_of_a_corner_never_skips_a_step() {
    let screens = [screen(-800., -300., 800., 600., 1.)];
    for info in CHICKENS.iter() {
        let size = MEDIUM * rig(info.id).height();
        for speed in [60., 120., 200.] {
            for sign in [1., -1.] {
                let edge = if sign > 0. { -800. } else { -0.01 };
                let mut target = Point {
                    x: edge + sign * 150.,
                    y: 0.,
                };
                let mut b = Bird::new(
                    1,
                    info.id,
                    0,
                    Point {
                        x: target.x - sign * size * GAP,
                        y: 0.,
                    },
                    target,
                );
                let mut g = Gestures::default();
                for n in 0..300 {
                    target.x = edge + sign * max(150. - n as f32 * speed / 60., 0.);
                    let old = b.pose.position;
                    tick(
                        &mut b,
                        &mut g,
                        &Input {
                            screens: &screens,
                            pointer: target,
                            dt: 1. / 60.,
                            ..Input::default()
                        },
                        size,
                    );
                    let step = b.pose.position.minus(old).length();
                    assert!(step < 8.01, "{step} {:?}", b.pose);
                }
                assert!(matches!(b.pose.behaviour, Watch | Peck), "{:?}", b.pose);
            }
        }
    }
}

#[test]
fn contact_uses_the_scale_under_the_feet_in_both_directions() {
    let mut worst = 0.;
    let mut contacts = 0;
    for info in CHICKENS.iter() {
        let r = rig(info.id);
        let size = MEDIUM * r.height();
        for (left, right) in [(1., 2.), (2., 1.), (1.25, 1.5)] {
            let screens = [
                screen(-800., -400., 800., 600., left),
                screen(0., -400., 800., 600., right),
            ];
            for x in [-60., -10., 10., 60.] {
                let sign = if x > 0. { 1. } else { -1. };
                for action in [Peck, Click, Drag] {
                    let target = Point { x, y: -120. };
                    let from = Point {
                        x: -190. * sign,
                        y: target.y,
                    };
                    let mut b = Bird::new(1, info.id, 0, from, target);
                    let mut g = Gestures::default();
                    let mut hit = false;
                    for n in 0..300 {
                        let input = Input {
                            dt: 1. / 60.,
                            screens: &screens,
                            pointer: if action == Drag && n == 0 {
                                from
                            } else {
                                target
                            },
                            pressed: Buttons(u8::from(n == 0 && action != Peck)),
                            held: Buttons(u8::from(action == Drag)),
                            ..Input::default()
                        };
                        tick(&mut b, &mut g, &input, size);
                        let a = b.pose;
                        let units = Desktop(&screens).place(a.position).units;
                        let pose = b.motion.pose(&a, size, units, input.dt, 0.);
                        if a.behaviour == action && (CONTACT..=RELEASE).contains(&a.phase) {
                            let tip = r.head_place(&pose)
                                - r.head_place_for_beak(&pose.head, Vec3::default());
                            let [u, v] = r.view_for_height(size, 1.).to_desktop(pose.to_world(tip));
                            let error = a
                                .position
                                .offset(Point { x: u, y: v }, units)
                                .minus(target)
                                .length();
                            worst = max(worst, error);
                            assert!(error < 0.001, "{} {left} {right} {error} {a:?}", info.name);
                            hit = true;
                            contacts += 1;
                            break;
                        }
                    }
                    assert!(hit, "{} {left} {right} {action:?} {:?}", info.name, b.pose);
                }
            }
        }
    }
    println!("{contacts} seam contacts, peak tip error {worst:.6}");
}

#[test]
fn daily_rest_starts_after_arrival_and_small_nudges_stay_quiet() {
    let mut b = Bird::new(1, ChickenId(0), 0, Point::default(), Point::default());
    let mut g = Gestures::default();
    let mut cues = VecDeque::new();
    let mut pecks = 0;
    for i in 0..18000 {
        let input = Input {
            dt: 1. / 60.,
            pointer: Point {
                x: MEDIUM * GAP + (i / 240) as f32 * 3.2,
                y: 0.,
            },
            ..Input::default()
        };
        b.advance(&input, &g.sample(&input, 1.), MEDIUM, &mut cues);
        pecks += cues.drain(..).filter(|c| c.sound == Sound::Peck).count();
    }
    println!("300 seconds of nudges, {pecks} gentle peck sounds");
    assert_eq!(pecks, usize::from(AUDIBLE_PECKS));
    let input = Input {
        dt: 0.1,
        pointer: Point { x: 2400., y: 0. },
        ..Input::default()
    };
    for _ in 0..100 {
        if b.pose.behaviour == Land {
            break;
        }
        tick(&mut b, &mut g, &input, MEDIUM);
        assert_eq!(b.quiet, 0.);
    }
    assert_eq!(b.pose.behaviour, Land);
    let mut seen = Vec::new();
    for _ in 0..620 {
        let spawn = b.advance(&input, &g.sample(&input, 1.), MEDIUM, &mut cues);
        let a = b.pose.behaviour;
        if matches!(a, Look | Forage | Settle | Sleep) && !seen.contains(&a) {
            let t = match a {
                Look => 12.,
                Forage => 30.,
                Settle => 40.,
                _ => 50.,
            };
            assert!((b.quiet - t).abs() < 0.11);
            seen.push(a);
        }
        if matches!(spawn, Some(Spawn::Egg)) {
            assert!((b.quiet - 60.).abs() < 0.11);
            assert_eq!(seen, [Look, Forage, Settle, Sleep]);
            return;
        }
    }
    panic!("no egg")
}

#[test]
fn turn_before_reversing_and_rise_before_departure() {
    for info in CHICKENS.iter() {
        let size = MEDIUM * rig(info.id).height();
        let from = Point::default();
        let target = Point {
            x: size * GAP,
            y: 0.,
        };
        let mut b = Bird::new(1, info.id, 0, from, target);
        let mut g = Gestures::default();
        b.rest = QUICK;
        for _ in 0..230 {
            tick(
                &mut b,
                &mut g,
                &Input {
                    pointer: target,
                    dt: 0.1,
                    ..Input::default()
                },
                size,
            );
        }
        assert_eq!(b.pose.behaviour, Sleep);
        for n in 0..100 {
            let before = b.pose;
            let input = Input {
                pointer: Point {
                    x: if n < 70 { -1600. } else { 2000. },
                    y: 0.,
                },
                dt: 1. / 60.,
                ..Input::default()
            };
            tick(&mut b, &mut g, &input, size);
            if n < 15 {
                assert_eq!(b.pose.position, from);
            }
            if b.pose.speed > 0. {
                let ahead = Point::heading(before.facing);
                assert!(
                    ahead.x * (b.pose.position.x - before.position.x) >= 0.,
                    "{} {n} {:?}",
                    info.name,
                    b.pose
                );
                assert!(b.pose.speed - before.speed <= FLY_SPEED / ACCELERATE * input.dt + 0.1);
            }
        }
        assert!(b.pose.position.x < 0.);
    }
}

#[test]
fn repeated_jabs_blend_from_the_visible_head() {
    let mut peak = 0.;
    for info in CHICKENS.iter() {
        let r = rig(info.id);
        let size = MEDIUM * r.height();
        let target = Point {
            x: size * GAP,
            y: 0.,
        };
        for delay in 5..=9 {
            let mut g = Gestures::default();
            let mut b = Bird::new(1, info.id, 0, Point::default(), target);
            let mut previous = r.rest_pose();
            for n in 0..=delay {
                let input = Input {
                    dt: 1. / 60.,
                    pointer: target,
                    pressed: Buttons(u8::from(n == 0 || n == delay)),
                    ..Input::default()
                };
                tick(&mut b, &mut g, &input, size);
                let p = b.motion.pose(&b.pose, size, 1., input.dt, 0.);
                if n == delay {
                    let delta = (r.head_place(&previous) - r.head_place(&p)).length()
                        * r.view_for_height(size, 1.).points_per_unit;
                    assert!(delta < 15., "{} {delay} {delta}", info.name);
                    peak = max(peak, delta);
                }
                previous = p;
            }
        }
    }
    println!("second click, largest first-frame head movement {peak:.3} pt");
}

#[test]
fn waking_sound_comes_before_the_startled_squawk() {
    let target = Point {
        x: MEDIUM * GAP,
        y: 0.,
    };
    let mut b = Bird::new(1, ChickenId(0), 0, Point::default(), target);
    b.pose.behaviour = Sleep;
    let mut cues = VecDeque::new();
    b.advance(
        &Input {
            pointer: target,
            ..Input::default()
        },
        &Events {
            pointer_moving: false,
            active: true,
            startled: true,
            dragging: false,
        },
        MEDIUM,
        &mut cues,
    );
    assert_eq!(
        cues.into_iter().map(|c| c.sound).collect::<Vec<_>>(),
        [Sound::Cluck, Sound::Squawk, Sound::Flap]
    );
}

#[test]
fn crosses_a_chain_of_displays_through_the_middle_screen() {
    let screens = [
        screen(-1400., -700., 800., 1100., 1.),
        screen(-600., -100., 600., 600., 1.5),
        screen(0., -700., 800., 1400., 1.25),
    ];
    let from = Point {
        x: -1300.,
        y: -620.,
    };
    let target = Point { x: 700., y: -620. };
    let mut b = Bird::new(1, ChickenId(0), 0, from, from);
    let mut g = Gestures::default();
    for pointer in [target, from] {
        for _ in 0..300 {
            let old = b.pose.position;
            tick(
                &mut b,
                &mut g,
                &Input {
                    screens: &screens,
                    dt: 1. / 60.,
                    pointer,
                    ..Input::default()
                },
                MEDIUM,
            );
            let step = old.minus(b.pose.position).length() / Desktop(&screens).place(old).units;
            assert!(step < 19.2, "{old:?} {:?} step {step}", b.pose);
            if b.pose.behaviour == Peck {
                break;
            }
        }
        assert_eq!(b.pose.behaviour, Peck);
    }
}

#[test]
fn a_moving_pointer_can_be_followed_on_foot_after_flight() {
    for id in [ChickenId(0), ChickenId(1), ChickenId(2)] {
        let size = MEDIUM * rig(id).height();
        // The last mouse report is held until a new one arrives. Include
        // one report per step as well as independent screen and mouse rates.
        for (hz, poll) in [
            (60, 60),
            (120, 120),
            (144, 144),
            (120, 125),
            (144, 125),
            (120, 60),
            (144, 60),
            (120, 30),
            (144, 30),
        ] {
            for speed in [150, 200, 300, 400, 700, 900] {
                let from = Point {
                    x: -size * GAP,
                    y: 0.,
                };
                let mut bird = Bird::new(1, id, 0, from, Point::default());
                let mut g = Gestures::default();
                let mut landed = false;
                let mut last = Vec::new();
                for i in 0..6 * hz {
                    let report = i * poll / hz;
                    let input = Input {
                        pointer: Point {
                            x: 900. + (speed * report) as f32 / poll as f32,
                            y: 0.,
                        },
                        dt: 1. / hz as f32,
                        ..Input::default()
                    };
                    let before = bird.pose;
                    tick(&mut bird, &mut g, &input, size);
                    let state = bird.pose.behaviour;
                    if i == 0 {
                        assert_eq!(state, Fly);
                    }
                    if before.behaviour == Fly && state == Fly {
                        assert!(
                            bird.pose.speed + 0.1 >= before.speed,
                            "{id:?} {speed} pt/s, {hz} Hz, {poll} reports/s: braked mid-flight"
                        );
                    }
                    landed |= state == Land;
                    if i >= 3 * hz && !last.contains(&state) {
                        last.push(state);
                    }
                }
                assert!(
                    landed && (last.contains(&Walk) || last.contains(&Run)),
                    "{id:?} {speed} pt/s at {hz} Hz, {poll} reports/s: {last:?}"
                );
                if rig(id).chicken().body != Body::Chick {
                    match speed {
                        150 => assert_eq!(last, [Walk]),
                        200 => assert!(last.contains(&Walk) && last.contains(&Run)),
                        300 | 400 => assert_eq!(last, [Run]),
                        _ => assert!([Walk, Run, Fly, Land].iter().all(|s| last.contains(s))),
                    }
                }
            }
        }
    }
}

#[test]
fn a_shake_during_descent_does_not_have_to_stop_before_the_hop() {
    let size = MEDIUM * rig(ChickenId(0)).height();
    for (hz, poll) in [
        (60, 60),
        (120, 120),
        (144, 144),
        (60, 125),
        (120, 125),
        (144, 125),
    ] {
        for frequency in [3., 4.] {
            let from = Point {
                x: -size * GAP,
                y: 0.,
            };
            let mut bird = Bird::new(1, ChickenId(0), 0, from, Point::default());
            let mut g = Gestures::default();
            g.sample(&Input::default(), 1.);
            let mut input = Input {
                pointer: Point { x: 900., y: 0. },
                dt: 1. / hz as f32,
                ..Input::default()
            };
            for _ in 0..(0.4 * hz as f32) as usize {
                tick(&mut bird, &mut g, &input, size);
            }
            assert_eq!(bird.pose.behaviour, Fly);
            for i in 1..=hz / 2 {
                let t = (i * poll / hz) as f32 / poll as f32;
                input.pointer.x = 900. + 80. * libm::sinf(TAU * t * frequency);
                tick(&mut bird, &mut g, &input, size);
                if bird.pose.behaviour == Startle {
                    break;
                }
            }
            assert_eq!(
                bird.pose.behaviour, Startle,
                "{frequency} Hz at {hz} steps/s, {poll} reports/s"
            );
        }
    }
}

#[test]
fn parked_pointers_across_connected_displays() {
    let left = screen(-1920., -1080., 1920., 1080., 1.);
    let right = screen(0., -1080., 1920., 1080., 1.);
    let laptop = screen(-1920., 0., 1440., 900., 1.);
    let lower = screen(-1920., 0., 1920., 1080., 1.);
    let lower_right = screen(0., 0., 1920., 1080., 1.);
    for screens in [
        &[left, right, laptop][..],
        &[left, right, lower, lower_right],
        &[
            left,
            Screen {
                units_per_point: 1.5,
                ..right
            },
            laptop,
        ],
        &[
            left,
            right,
            Screen {
                units_per_point: 1.25,
                ..lower
            },
            Screen {
                units_per_point: 2.,
                ..lower_right
            },
        ],
    ] {
        // Deterministic points on every ordered pair of different screens.
        let mut seed = 42_u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.
        };
        let mut spot = |s: Screen| {
            let r = s.frame;
            Point {
                x: r.x + r.w * random(),
                y: r.y + r.h * random(),
            }
        };
        let size = MEDIUM * rig(ChickenId(0)).height();
        for trial in 0..1000 {
            let start = trial % screens.len();
            let end = (start + 1 + trial / screens.len() % (screens.len() - 1)) % screens.len();
            let from = spot(screens[start]);
            let pointer = spot(screens[end]);
            let mut bird = Bird::new(1, ChickenId(0), 0, from, from);
            let mut hatchling = Hatchling::hatch(3, bird.pose, from, trial as u64);
            let chick = MEDIUM * rig(hatchling.bird.pose.chicken).height();
            let mut g = Gestures::default();
            let mut pecked = false;
            let input = Input {
                screens,
                pointer,
                dt: 1. / 60.,
                ..Input::default()
            };
            for _ in 0..12 * 60 {
                tick(&mut bird, &mut g, &input, size);
                let prev = hatchling.bird.pose.position;
                hatchling.advance(bird.pose, &input, size, chick, false, &mut VecDeque::new());
                let pos = hatchling.bird.pose.position;
                assert_eq!(Desktop(screens).place(pos).position, pos);
                assert!(
                    pos.minus(prev).length()
                        <= FLY_SPEED * input.dt * Desktop(screens).place(prev).units + 0.02
                );
                pecked |= bird.pose.behaviour == Peck;
                if pecked && hatchling.bird.pose.behaviour == Look {
                    break;
                }
            }
            let hatchling = hatchling.bird.pose;
            let size = size * Desktop(screens).place(bird.pose.position).units;
            assert!(
                pecked
                    && hatchling.behaviour == Look
                    && hatchling.position.minus(bird.pose.position).length() <= size,
                "{from:?} to {pointer:?} {:?} {hatchling:?}",
                bird.pose
            );
            assert!(hatchling.position.minus(pointer).length() > 0.45 * size);
            let desktop = Desktop(screens);
            assert_eq!(
                desktop.screen(hatchling.position),
                desktop.screen(bird.pose.position),
                "{from:?} to {pointer:?} {:?} {hatchling:?}",
                bird.pose
            );
        }
    }
}

#[test]
fn a_parked_pointer_keeps_its_approach_and_first_peck() {
    let id = ChickenId(0);
    let size = MEDIUM * rig(id).height();
    // First peck frame at 60 Hz, measured from the jump.
    for (x, expected) in [(80., 69), (250., 93), (400., 113), (900., 95), (-900., 104)] {
        let mut bird = Bird::new(
            1,
            id,
            0,
            Point {
                x: -size * GAP,
                y: 0.,
            },
            Point::default(),
        );
        let mut g = Gestures::default();
        g.sample(&Input::default(), 1.);
        let input = Input {
            pointer: Point { x, y: 0. },
            dt: 1. / 60.,
            ..Input::default()
        };
        for frame in 1..=expected {
            tick(&mut bird, &mut g, &input, size);
            assert_eq!(
                bird.pose.behaviour == Peck,
                frame == expected,
                "{x} pt, frame {frame}"
            );
        }
    }
}

#[test]
fn the_hatchling_rounds_a_parked_pointer_on_the_way_to_the_hen() {
    let hen = Bird::new(
        1,
        ChickenId(0),
        42,
        Point::default(),
        Point { x: -36., y: 0. },
    );
    let input = Input {
        dt: 1. / 60.,
        pointer: hen.pose.aim,
        ..Input::default()
    };
    let mut hatchling = Hatchling::hatch(3, hen.pose, Point { x: -530., y: 0. }, 42);
    let size = MEDIUM * rig(hen.pose.chicken).height();
    let chick = MEDIUM * rig(hatchling.bird.pose.chicken).height();
    for _ in 0..300 {
        hatchling.advance(hen.pose, &input, size, chick, false, &mut VecDeque::new());
        let feet = hatchling.bird.pose.position;
        assert!(feet.minus(input.pointer).length() > 0.45 * size, "{feet:?}");
        assert!(
            feet.minus(hen.pose.position).length() > 0.55 * size,
            "{feet:?}"
        );
    }
    assert_eq!(hatchling.bird.pose.behaviour, Look);
    assert!(hatchling.bird.pose.position.x > 0.);
}

#[test]
fn the_hatchling_flies_before_a_long_run_opens_a_wide_gap() {
    let id = ChickenId(0);
    let size = MEDIUM * rig(id).height();
    let mut hen = Bird::new(1, id, 0, Point::default(), Point::default());
    let mut hatchling = Hatchling::hatch(3, hen.pose, Point { x: -size, y: 0. }, 0);
    let chick = MEDIUM * rig(hatchling.bird.pose.chicken).height();
    let mut gestures = Gestures::default();
    let mut flew = false;
    for i in 0..600 {
        let input = Input {
            dt: 1. / 60.,
            pointer: Point {
                x: 40. + i as f32 * 5.,
                y: 0.,
            },
            ..Input::default()
        };
        tick(&mut hen, &mut gestures, &input, size);
        hatchling.advance(hen.pose, &input, size, chick, false, &mut VecDeque::new());
        let pose = hatchling.bird.pose;
        flew |= pose.behaviour == Fly;
        assert!(pose.position.minus(hen.pose.position).length() < 3. * size);
    }
    assert!(flew);
}

#[test]
fn a_full_speed_walk_does_not_make_the_hatchling_flicker_between_gaits() {
    for hz in [60, 120, 144] {
        let id = ChickenId(0);
        let size = MEDIUM * rig(id).height();
        let mut hen = Bird::new(1, id, 0, Point::default(), Point { x: 80., y: 0. });
        let mut hatchling = Hatchling::hatch(3, hen.pose, Point { x: -size, y: 0. }, 0);
        let chick = MEDIUM * rig(hatchling.bird.pose.chicken).height();
        let mut gestures = Gestures::default();
        let mut ran = false;
        let mut flipped = 0;
        for i in 0..hz * 20 {
            let input = Input {
                dt: 1. / hz as f32,
                pointer: Point {
                    x: 80. + i as f32 * WALK_SPEED / hz as f32,
                    y: 0.,
                },
                ..Input::default()
            };
            tick(&mut hen, &mut gestures, &input, size);
            assert_eq!(hen.pose.behaviour, Walk);
            assert!((hen.pose.speed - WALK_SPEED).abs() < 0.1);
            let old = hatchling.bird.pose.behaviour;
            hatchling.advance(hen.pose, &input, size, chick, false, &mut VecDeque::new());
            let now = hatchling.bird.pose.behaviour;
            ran |= now == Run;
            assert_ne!(now, Fly);
            flipped += usize::from(matches!((old, now), (Walk, Run) | (Run, Walk)));
            if (i + 1) % hz == 0 {
                assert!(flipped <= 3, "{flipped} flips in one second at {hz} Hz");
                flipped = 0;
            }
        }
        assert!(ran);
    }
}

#[test]
fn the_hatchling_keeps_its_place_and_pecks_quietly_while_the_hen_forages() {
    for id in [ChickenId(0), ChickenId(9)] {
        let size = MEDIUM * rig(id).height();
        let mut hen = Bird::new(
            1,
            id,
            0,
            Point::default(),
            Point {
                x: size * GAP,
                y: 0.,
            },
        );
        let mut hatchling = Hatchling::hatch(3, hen.pose, Point { x: -size, y: 0. }, 42);
        let chick = MEDIUM * rig(hatchling.bird.pose.chicken).height();
        let mut calls = VecDeque::new();
        let mut pecks = 0;
        for i in 0..25 * 60 {
            let mut pointer = hen.pose.aim;
            if i >= 180 {
                pointer = pointer.offset(Point::heading(TAU * i as f32 / 30.), 5.);
            }
            let input = Input {
                dt: 1. / 60.,
                pointer,
                ..Input::default()
            };
            hen.pose.behaviour = if i < 600 { Peck } else { Forage };
            let prev = hatchling.bird.pose;
            hatchling.advance(hen.pose, &input, size, chick, false, &mut calls);
            let now = hatchling.bird.pose;
            if i >= 180 {
                assert_eq!(prev.position, now.position);
            }
            pecks += usize::from(prev.behaviour != Peck && now.behaviour == Peck);
        }
        assert!((3..=5).contains(&pecks));
        assert!(calls.is_empty());
    }
}

#[test]
fn forage_taps_vary_the_gap_and_average_one_in_three() {
    let mut taps = ForageTaps::new(45);
    let mut last = 0;
    let mut gap = 0;
    let mut count = 0;
    for beat in 1..=3000 {
        assert!(!taps.contact(beat == 1, false));
        if taps.contact(false, true) {
            if last == 0 {
                assert!(beat <= 3);
            } else {
                assert_ne!(beat - last, gap);
                gap = beat - last;
                assert!((2..=4).contains(&gap));
            }
            last = beat;
            count += 1;
        }
        assert!(!taps.contact(false, true));
    }
    assert!((975..=1025).contains(&count));
}

#[test]
fn forage_taps_are_quiet_and_only_on_the_first_grounded_picture() {
    for info in CHICKENS.iter() {
        for hz in [60, 144] {
            let mut sim = crate::Sim::new(crate::Config {
                seed: u64::from(info.id.0),
                ..Default::default()
            });
            sim.set_chicken(info.id);
            let mut display = screen(-800., -300., 1600., 600., 1.);
            display.pixels_per_unit = 0.;
            let mut input = Input {
                screens: &[display],
                dt: 0.1,
                ..Default::default()
            };
            let mut down = false;
            let mut contacts = 0;
            let mut taps = 0;
            let mut pointer = 0;
            let mut random = None;
            for i in 0..290 + 12 * hz {
                if i == 290 {
                    input.dt = 1. / hz as f32;
                }
                sim.step(&input);
                let b = sim.bird.as_ref().unwrap();
                let a = b.pose;
                if a.behaviour == Forage {
                    assert_eq!(*random.get_or_insert(b.random), b.random);
                }
                let samples = FORAGE_CYCLE * hz.max(120) as f32;
                let phase = (a.phase * samples).round() / samples;
                let grounded = a.behaviour == Forage && (0.48..=0.61).contains(&phase);
                let contact = grounded && !down;
                down = grounded;
                contacts += usize::from(contact);
                while let Some(cue) = sim.take_cue() {
                    if cue.sound == Sound::Peck {
                        if a.behaviour == Peck {
                            assert_eq!(cue.gain, 0.36);
                            pointer += 1;
                        } else {
                            assert!(contact, "{a:?}");
                            assert_eq!(cue.gain, 0.20);
                            taps += 1;
                        }
                    }
                }
            }
            assert_eq!(pointer, 5);
            assert_eq!(contacts, 8);
            assert!((2..=4).contains(&taps));
        }
    }
}
