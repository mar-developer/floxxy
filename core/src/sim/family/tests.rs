use super::*;
use crate::{Buttons, ChickenId, Config, Screen, Sim, Size, Sound};

fn screen(x: f32, y: f32, units_per_point: f32) -> Screen {
    Screen {
        frame: Rect {
            x,
            y,
            w: 1200.,
            h: 900.,
        },
        units_per_point,
        pixels_per_unit: 0.,
    }
}

fn wait(sim: &mut Sim, input: Input, steps: usize) {
    for _ in 0..steps {
        sim.step(&input);
    }
}

#[test]
fn three_single_eggs_in_an_hour_with_or_without_wakes() {
    let screens = [screen(-600., -450., 1.)];
    let input = Input {
        dt: 1. / 16.,
        screens: &screens,
        ..Input::default()
    };
    for (quick, first, hatch, again) in [(false, 960, 960, 960), (true, 512, 128, 192)] {
        for wakes in [false, true] {
            let mut sim = Sim::new(Config::default());
            sim.set_quick_rest(quick);
            let mut pops = Vec::new();
            let mut cheeps = Vec::new();
            let mut wake = first + hatch + 40;
            let mut previous = None;
            for step in 1..=57600 {
                let scroll = if wakes && step == wake {
                    wake += first + hatch + 40;
                    1.
                } else {
                    0.
                };
                sim.step(&Input { scroll, ..input });
                let egg = sim.egg.as_ref().map(|e| e.id);
                if previous.is_some() && egg.is_some() {
                    assert_eq!(previous, egg);
                }
                previous = egg;
                while let Some(c) = sim.take_cue() {
                    match c.sound {
                        Sound::EggPop => {
                            assert!(egg.is_some());
                            pops.push(step);
                        }
                        Sound::Cheep => cheeps.push(step),
                        _ => {}
                    }
                }
                assert!(sim.hatchlings.len() <= 3);
            }
            let interval = if wakes {
                first + hatch + 40
            } else {
                hatch + again
            };
            assert_eq!(pops, [first, first + interval, first + 2 * interval]);
            assert_eq!(cheeps, pops.iter().map(|t| t + hatch).collect::<Vec<_>>());
            assert_eq!(sim.animations().len(), 4);
            assert!(sim.egg.is_none());
        }
    }
}

#[test]
fn short_rests_do_not_accumulate_and_a_wake_does_not_discard_a_waiting_egg() {
    let screens = [screen(-600., -450., 1.)];
    let input = Input {
        dt: 1. / 16.,
        screens: &screens,
        ..Input::default()
    };
    for (quick, first, hatch) in [(false, 960, 960), (true, 512, 128)] {
        let mut sim = Sim::new(Config::default());
        sim.set_quick_rest(quick);
        for count in 0..=3 {
            for _ in 0..8 {
                sim.step(&Input {
                    scroll: 1.,
                    ..input
                });
                wait(&mut sim, input, first - 1);
                assert!(sim.egg.is_none());
                assert_eq!(sim.hatchlings.len(), count);
            }
            sim.step(&input);
            if count < 3 {
                let id = sim.egg.as_ref().unwrap().id;
                sim.step(&Input {
                    scroll: 1.,
                    ..input
                });
                wait(&mut sim, input, hatch - 1);
                assert_eq!(sim.egg.as_ref().unwrap().id, id);
                assert_eq!(sim.hatchlings.len(), count + 1);
                sim.step(&Input {
                    scroll: 1.,
                    ..input
                });
                wait(&mut sim, input, 18);
            } else {
                wait(&mut sim, input, first + hatch);
                assert!(sim.egg.is_none());
            }
        }
    }
}

fn brood(screens: &[Screen]) -> Sim {
    let mut sim = Sim::new(Config::default());
    sim.set_quick_rest(true);
    wait(
        &mut sim,
        Input {
            dt: 0.1,
            screens,
            ..Input::default()
        },
        900,
    );
    assert_eq!(sim.hatchlings.len(), 3);
    sim
}

#[test]
fn everyone_arrives_and_stands_clear_on_the_hens_screen() {
    let tl = screen(-1200., -900., 1.);
    let tr = screen(0., -900., 1.5);
    let bl = screen(-1200., 0., 1.25);
    let br = screen(0., 0., 2.);
    for screens in [&[tl][..], &[tl, tr, bl], &[tl, tr, bl, br]] {
        let desktop = Desktop(screens);
        let mut sim = brood(screens);
        let mut seed = 42u32;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.
        };
        for n in 0..120 {
            let r = screens[n % screens.len()].frame;
            let pointer = Point {
                x: r.x + random() * r.w,
                y: r.y + random() * r.h,
            };
            let input = Input {
                dt: 0.05,
                screens,
                pointer,
                ..Input::default()
            };
            wait(&mut sim, input, 240);
            let hen = sim.animations().next().unwrap();
            let span = MEDIUM * desktop.place(hen.position).units;
            for (i, chick) in sim.animations().enumerate().skip(1) {
                assert!(
                    matches!(
                        chick.behaviour,
                        Behaviour::Look | Behaviour::Peck | Behaviour::Watch
                    ),
                    "{n} {pointer:?} {hen:?} {chick:?}"
                );
                assert_eq!(
                    desktop.screen(chick.position),
                    desktop.screen(hen.position),
                    "{n} {hen:?} {chick:?}"
                );
                assert!(chick.position.minus(pointer).length() > 0.55 * span);
                assert!(chick.position.minus(hen.position).length() < 2.2 * span);
                for earlier in sim.animations().take(i) {
                    assert!(
                        chick.position.minus(earlier.position).length() > 0.6 * span,
                        "{n} {earlier:?} {chick:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn four_birds_replay_in_order_and_jump_in_turn() {
    let screens = [screen(-600., -450., 1.)];
    let mut a = brood(&screens);
    let mut b = brood(&screens);
    let display = [Screen {
        pixels_per_unit: 0.5,
        ..screens[0]
    }];
    let mut jumps = [None; FLOCK];
    let mut cheeps = 0;
    while a.take_cue().is_some() {}
    while b.take_cue().is_some() {}
    for i in 0..240 {
        let input = Input {
            dt: 1. / 60.,
            screens: &display,
            pressed: Buttons(u8::from(matches!(i, 20 | 24 | 28 | 32))),
            pointer: Point {
                x: if i > 90 { 420. } else { 0. },
                y: 0.,
            },
            ..Default::default()
        };
        assert_eq!(a.step(&input), b.step(&input));
        assert!(a.animations().eq(b.animations()));
        assert_eq!(a.cues, b.cues);
        cheeps += a.cues.iter().filter(|c| c.sound == Sound::Cheep).count();
        a.cues.clear();
        b.cues.clear();
        for (j, bird) in a.animations().enumerate() {
            if bird.behaviour == Behaviour::Startle {
                jumps[j].get_or_insert(i);
            }
        }
        assert_eq!(a.picture_count(), b.picture_count());
        let mut last = f32::NEG_INFINITY;
        for j in 0..a.picture_count() {
            let p = a.picture(j);
            let q = b.picture(j);
            assert_eq!((p.id, p.x, p.y, p.changed), (q.id, q.x, q.y, q.changed));
            assert!(p.pixels == q.pixels);
            assert!((0..j).all(|k| a.picture(k).id != p.id));
            let y = a
                .animations()
                .find(|bird| bird.id == p.id)
                .map_or(f32::INFINITY, |bird| bird.position.y);
            assert!(last <= y + 2.);
            last = y;
        }
    }
    assert!(
        jumps.map(Option::unwrap).windows(2).all(|w| w[0] < w[1]),
        "{jumps:?}"
    );
    assert!(cheeps <= 1);
}

#[test]
fn size_keeps_all_three_but_pause_or_a_new_pick_removes_them() {
    for pause in [false, true] {
        let mut sim = brood(&[screen(-600., -450., 1.)]);
        let ids = sim.animations().map(|a| a.id).collect::<Vec<_>>();
        let input = Input {
            dt: 0.1,
            ..Input::default()
        };
        for size in [Size::Small, Size::Large] {
            sim.set_size(size);
            sim.step(&input);
            assert!(sim.animations().map(|a| a.id).eq(ids.iter().copied()));
            assert_eq!(sim.picture_count(), 4);
        }
        if pause {
            sim.set_paused(true);
            assert_eq!(sim.picture_count(), 0);
            sim.set_paused(false);
        } else {
            sim.set_chicken(ChickenId(3));
        }
        sim.step(&input);
        assert_eq!(sim.picture_count(), 1);
        assert_eq!(sim.animations().len(), 1);
    }
}

fn park(sim: &mut Sim, p: Point, ticks: usize) {
    wait(
        sim,
        Input {
            dt: 0.1,
            pointer: p,
            screens: &[screen(-800., -600., 1.)],
            ..Input::default()
        },
        ticks,
    );
}

#[test]
fn a_point_of_drift_cannot_move_the_sleeping_family_across_the_hen() {
    let mut sim = Sim::new(Config::default());
    sim.set_quick_rest(true);
    park(&mut sim, Point { x: 30., y: 300. }, 10);
    park(&mut sim, Point::default(), 880);
    let feet = sim.animations().map(|a| a.position).collect::<Vec<_>>();
    assert!(feet[0].x.abs() < 1.);
    for _ in 0..40 {
        park(
            &mut sim,
            Point {
                x: feet[0].x.signum(),
                y: 0.,
            },
            1,
        );
        for (a, p) in sim.animations().zip(&feet) {
            assert_eq!(a.behaviour, Behaviour::Sleep);
            assert_eq!(a.position, *p);
        }
    }
}

#[test]
fn neither_laying_nor_hatching_disturbs_sleepers() {
    for k in 0..16 {
        let mut sim = Sim::new(Config::default());
        sim.set_quick_rest(true);
        let target = if k < 8 {
            Point::default()
        } else {
            Point {
                x: if k % 2 == 0 { 792. } else { -792. },
                y: if k % 4 < 2 { 592. } else { -592. },
            }
        };
        park(
            &mut sim,
            Point::default().offset(Point::heading(k as f32 * TAU / 8.), 300.),
            10,
        );
        park(&mut sim, target, 500);
        for count in 1..=2 {
            let old = sim.animations().skip(1).copied().collect::<Vec<_>>();
            assert_eq!(old.len(), count);
            for _ in 0..200 {
                park(&mut sim, target, 1);
                for (a, prev) in sim.animations().skip(1).zip(&old) {
                    assert_eq!(a.behaviour, Behaviour::Sleep, "{k} {a:?}");
                    assert_eq!(a.position, prev.position);
                    assert_eq!(a.facing, prev.facing);
                }
            }
        }
    }
}

#[test]
fn the_first_chick_stands_and_sleeps_clear_of_the_waiting_second_egg() {
    let mut sim = Sim::new(Config::default());
    // On Daily the hen can wake, walk away and fall asleep again before it hatches.
    park(&mut sim, Point::default(), 1810);
    let egg = sim.egg.as_ref().unwrap().resting_place();
    let pointer = Point {
        x: egg.x - 90.,
        ..egg
    };
    for (ticks, asleep) in [(80, false), (480, true)] {
        park(&mut sim, pointer, ticks);
        assert_eq!(sim.hatchlings.len(), 1);
        assert_eq!(sim.egg.as_ref().unwrap().position(), egg);
        let chick = sim.animations().nth(1).unwrap();
        assert_eq!(chick.behaviour == Behaviour::Sleep, asleep);
        let gap = chick.position.minus(egg).length();
        assert!(
            gap >= EGG_GAP * MEDIUM - STOP,
            "{gap} pt at {:?}",
            chick.behaviour
        );
    }
}

#[test]
fn small_corrections_leave_clear_standing_places_alone() {
    for dx in [4., 15.] {
        for k in 0..16 {
            let mut sim = brood(&[screen(-800., -600., 1.)]);
            let mut pointer = Point::default().offset(Point::heading(k as f32 * TAU / 16.), 300.);
            park(&mut sim, pointer, 40);
            let old = sim
                .animations()
                .skip(1)
                .map(|a| a.position)
                .collect::<Vec<_>>();
            pointer.x += dx;
            for _ in 0..20 {
                park(&mut sim, pointer, 1);
                let hen = sim.animations().next().unwrap().position;
                if old.iter().all(|q| {
                    q.minus(pointer).length() >= CLEARANCE * MEDIUM
                        && q.minus(hen).length() >= STAND_GAP * MEDIUM
                }) {
                    for (c, p) in sim.animations().skip(1).zip(&old) {
                        assert_eq!(c.position, *p, "{k} {dx}");
                    }
                }
            }
        }
    }
}

#[test]
fn running_level_does_not_swap_the_front_chick_at_every_crossing() {
    let screens = [screen(-800., -600., 1.)];
    let mut sim = brood(&screens);
    let desktop = Desktop(&[Screen {
        pixels_per_unit: 1.,
        ..screens[0]
    }]);
    let ids = sim.animations().map(|a| a.id).collect::<Vec<_>>();
    for (y, front) in [(4., 2), (-1., 2), (1., 2), (-4., 1), (1., 1)] {
        for (i, chick) in sim.hatchlings.iter_mut().enumerate() {
            chick.bird.pose.position.y = [20., 20. + y, 100.][i];
        }
        sim.draw(&desktop, 0., 0.);
        assert_eq!(sim.picture(2).id, ids[front]);
    }
}
