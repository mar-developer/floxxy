use floxxy_core::{Behaviour::*, *};

fn sample(x: f32) -> Input<'static> {
    Input {
        dt: 0.05,
        pointer: Point { x, y: 250. },
        ..Input::default()
    }
}

fn pose(sim: &Sim) -> Animation {
    *sim.animations().next().unwrap()
}

fn ticks(sim: &mut Sim, input: Input, n: usize) -> Animation {
    for _ in 0..n {
        sim.step(&input);
    }
    pose(sim)
}

fn sounds(sim: &mut Sim) -> Vec<Sound> {
    std::iter::from_fn(|| sim.take_cue())
        .map(|cue| {
            assert!((0. ..=1.).contains(&cue.gain));
            cue.sound
        })
        .collect()
}

fn new(id: u16) -> Sim {
    let mut sim = Sim::new(Config::default());
    sim.set_chicken(ChickenId(id));
    sim.set_quick_rest(true);
    sim.step(&sample(200.));
    sim
}

#[test]
fn chases_turns_and_lands_short_of_the_pointer() {
    let mut sim = new(0);
    let start = pose(&sim);
    assert!(start.position.x < 200. && start.position.x > 140.);
    let walk = ticks(&mut sim, sample(270.), 1);
    assert_eq!(walk.behaviour, Walk);
    let run = ticks(&mut sim, sample(470.), 1);
    assert_eq!(run.behaviour, Run);
    assert!(walk.speed > 0. && run.speed > walk.speed);
    let fly = ticks(&mut sim, sample(1350.), 1);
    assert_eq!(fly.behaviour, Fly);
    assert!(fly.speed > run.speed && fly.height > 0.);
    assert_eq!(sounds(&mut sim), [Sound::Flap]);
    for _ in 0..40 {
        let now = ticks(&mut sim, sample(1350.), 1);
        assert!(now.position.x < 1350.);
        if now.behaviour == Land {
            assert_eq!(now.height, 0.);
            assert!((1300. ..1340.).contains(&now.position.x));
            let turn = ticks(&mut sim, sample(100.), 1);
            assert!(turn.facing.abs() > 0. && turn.facing.abs() < 1.);
            return;
        }
    }
    panic!("never landed");
}

#[test]
fn still_pointer_repeats_but_a_short_click_jabs_once_at_its_saved_location() {
    let mut sim = new(0);
    ticks(&mut sim, sample(200.), 60);
    let pecks = sounds(&mut sim);
    assert!(pecks.len() >= 2 && pecks.iter().all(|s| *s == Sound::Peck));
    let press = Input {
        pressed: Buttons(Buttons::LEFT),
        ..sample(205.)
    };
    assert_eq!(ticks(&mut sim, press, 1).behaviour, Click);
    let moving = ticks(&mut sim, sample(280.), 1);
    assert_eq!(moving.behaviour, Click);
    assert_eq!(moving.aim, press.pointer);
    assert_ne!(ticks(&mut sim, sample(280.), 5).behaviour, Click);
    assert_eq!(sounds(&mut sim), [Sound::Peck]);
}

#[test]
fn bursts_and_shakes_startle_and_feathers_drift_fade_and_expire() {
    for shake in [true, false] {
        let mut sim = new(0);
        for x in [300., 200., 300., 200.] {
            let input = if shake {
                sample(x)
            } else {
                Input {
                    pressed: Buttons(Buttons::RIGHT),
                    ..sample(200.)
                }
            };
            sim.step(&input);
        }
        assert_eq!(pose(&sim).behaviour, Startle);
        assert!(sounds(&mut sim).ends_with(&[Sound::Squawk, Sound::Flap]));
        assert!((2..=3).contains(&sim.picture_count()));
        let feather = sim.picture(1);
        let (id, y) = (feather.id, feather.y);
        assert!(ticks(&mut sim, sample(200.), 4).height > 0.);
        ticks(&mut sim, sample(200.), 15);
        let later = sim.picture(1);
        assert_eq!(later.id, id);
        assert!(later.changed && later.y > y);
        assert!(later.pixels.as_chunks::<4>().0.iter().all(|p| p[3] < 128));
        ticks(&mut sim, sample(200.), 12);
        assert_eq!(sim.picture_count(), 1);
    }
}

#[test]
fn slow_clicks_and_small_reversals_do_not_startle() {
    let mut sim = new(0);
    for _ in 0..6 {
        sim.step(&Input {
            pressed: Buttons(1),
            ..sample(200.)
        });
        for x in [204., 200., 204., 200., 204., 200.] {
            sim.step(&sample(x));
        }
    }
    assert!(!sounds(&mut sim).contains(&Sound::Squawk));
}

#[test]
fn scratch_reverses_and_drag_keeps_the_pointer_in_reach_until_release() {
    let mut sim = new(0);
    for scroll in [0.25_f32, -0.25] {
        let frame = ticks(
            &mut sim,
            Input {
                scroll,
                ..sample(200.)
            },
            1,
        );
        assert_eq!(frame.behaviour, Behaviour::Scratch);
        assert_eq!(frame.scratch_direction, scroll.signum() as i8);
    }
    let drag = Input {
        held: Buttons(Buttons::MIDDLE),
        ..sample(1200.)
    };
    let chase = ticks(&mut sim, drag, 1);
    assert_eq!(chase.behaviour, Fly);
    assert!(chase.position.x < 300.);
    let tug = ticks(&mut sim, drag, 25);
    assert_eq!(tug.behaviour, Drag);
    assert_eq!(tug.aim, drag.pointer);
    assert!((1150. ..1200.).contains(&tug.position.x));
    assert_eq!(ticks(&mut sim, drag, 1).behaviour, Drag);
    assert_ne!(ticks(&mut sim, sample(1200.), 1).behaviour, Drag);
}

#[test]
fn rests_in_order_slows_down_and_only_the_rooster_crows_on_waking() {
    let input = Input {
        dt: 0.1,
        ..sample(200.)
    };
    for info in Sim::catalog() {
        let mut sim = new(info.id.0);
        sim.step(&input);
        let mut stages = vec![];
        for _ in 0..230 {
            let step = sim.step(&input);
            let state = pose(&sim).behaviour;
            if matches!(state, Look | Forage | Settle | Sleep) {
                if let Some((s, interval)) = stages.last_mut()
                    && *s == state
                {
                    *interval = step.next_in;
                } else {
                    assert_eq!(step.next_in, 1. / 60., "blending into {state:?}");
                    stages.push((state, step.next_in));
                }
            }
        }
        assert_eq!(
            stages.iter().map(|&(s, _)| s).collect::<Vec<_>>(),
            [Look, Forage, Settle, Sleep]
        );
        assert!(stages[..3].iter().all(|s| s.1 == 1. / 60.));
        assert_eq!(stages[3].1, 1. / 30.);
        let calls = sounds(&mut sim);
        assert!(calls.contains(&Sound::Coo));
        assert_eq!(calls.contains(&Sound::Cheep), info.body == Body::Chick);
        assert_eq!(calls.contains(&Sound::Cluck), info.body != Body::Chick);
        assert!(!calls.contains(&Sound::Crow));
        assert_ne!(ticks(&mut sim, sample(210.), 1).behaviour, Sleep);
        assert_eq!(
            sounds(&mut sim).contains(&Sound::Crow),
            info.body == Body::Rooster
        );
    }
}

#[test]
fn daily_rest_finishes_settling_and_sleep_before_a_hen_lays() {
    let input = Input {
        dt: 0.1,
        ..sample(200.)
    };
    for info in Sim::catalog() {
        let mut sim = new(info.id.0);
        sim.set_quick_rest(false);
        assert_eq!(ticks(&mut sim, input, 399).behaviour, Forage);
        assert_eq!(ticks(&mut sim, input, 1).behaviour, Settle);
        let seated = ticks(&mut sim, input, 99);
        assert_eq!(seated.behaviour, Settle);
        assert!(seated.phase > 0.98);
        assert_eq!(ticks(&mut sim, input, 1).behaviour, Sleep);
        assert_eq!(ticks(&mut sim, input, 99).behaviour, Sleep);
        assert_eq!(sim.picture_count(), 1);
        assert_eq!(ticks(&mut sim, input, 1).behaviour, Sleep);
        assert_eq!(
            sounds(&mut sim).contains(&Sound::EggPop),
            info.body == Body::Hen
        );
        assert_eq!(ticks(&mut sim, input, 10).behaviour, Sleep);
        assert_eq!(sim.picture_count(), 1 + usize::from(info.body == Body::Hen));
    }
}

#[test]
fn the_egg_waits_then_rocks_cracks_and_hatches_before_another_rest() {
    let input = Input {
        dt: 0.1,
        ..sample(200.)
    };
    for (quick, lay, hatch) in [(true, 320, 80), (false, 600, 600)] {
        let mut sim = new(0);
        sim.set_quick_rest(quick);
        ticks(&mut sim, input, lay - 1);
        assert_eq!(sim.picture_count(), 1);
        ticks(&mut sim, input, 1);
        assert_eq!(sim.picture_count(), 2);
        assert_eq!(sounds(&mut sim).last(), Some(&Sound::EggPop));
        let egg = sim.picture(1).id;
        ticks(&mut sim, input, hatch - 32);
        assert_eq!(sim.step(&input).next_in, 1. / 30.);
        assert_eq!(sim.picture(1).id, egg);
        assert!(!sim.picture(1).changed);
        ticks(&mut sim, input, 28);
        assert!(sim.picture(1).changed);
        ticks(&mut sim, input, 2);
        assert_eq!(sim.animations().len(), 1);
        ticks(&mut sim, input, 1);
        assert_eq!(sounds(&mut sim), [Sound::Cheep]);
        assert_eq!(sim.picture_count(), 3);
        assert_eq!(sim.animations().len(), 2);
        ticks(&mut sim, input, 35);
        assert_eq!(sim.picture_count(), 2);
        assert!((0..2).all(|i| sim.picture(i).id != egg));
        assert!(sim.animations().all(|a| a.behaviour == Sleep));
        assert_eq!(sim.step(&input).next_in, 1. / 30.);
        ticks(&mut sim, sample(320.), 5);
        ticks(&mut sim, input, lay + 60);
        assert!(sounds(&mut sim).contains(&Sound::EggPop));
        assert_eq!(sim.picture_count(), 3);
    }
}

#[test]
fn chick_eventually_stumbles_during_a_sustained_run() {
    let mut sim = new(2);
    for _ in 0..110 {
        let target = pose(&sim).position.x + 270.;
        if ticks(&mut sim, sample(target), 1).behaviour == Stumble {
            assert!(sounds(&mut sim).contains(&Sound::Cheep));
            return;
        }
    }
    panic!("no stumble during the run");
}

#[test]
fn pause_freezes_motion_discards_cues_and_forces_a_fresh_picture_on_resume() {
    let mut sim = new(0);
    let before = ticks(&mut sim, sample(1200.), 1);
    sim.set_paused(true);
    assert_eq!(ticks(&mut sim, sample(1400.), 20), before);
    assert!(sim.paused() && sim.take_cue().is_none());
    assert_eq!(sim.picture_count(), 0);
    sim.set_paused(false);
    sim.step(&sample(1200.));
    assert!(sim.picture(0).changed);
    assert_eq!(sim.picture(0).id, before.id);
}

#[test]
fn long_sweeps_are_not_a_shake_even_with_fast_individual_samples() {
    let mut sim = new(0);
    for _ in 0..3 {
        for step in (1..=10).chain((0..10).rev()) {
            sim.step(&sample(200. + step as f32 * 35.));
        }
    }
    assert!(!sounds(&mut sim).contains(&Sound::Squawk));
}

#[test]
fn a_short_slip_does_not_cancel_a_click_and_a_far_press_keeps_chasing() {
    let mut sim = new(0);
    for i in 0..6 {
        let frame = ticks(
            &mut sim,
            Input {
                dt: 1. / 60.,
                held: Buttons(1),
                pressed: Buttons(u8::from(i == 0)),
                ..sample(if i >= 2 { 201. } else { 200. })
            },
            1,
        );
        assert_eq!(frame.behaviour, Click);
    }
    let a = ticks(
        &mut sim,
        Input {
            held: Buttons(1),
            ..sample(1200.)
        },
        1,
    );
    assert_eq!(a.behaviour, Fly);
    assert!(a.speed <= 1151. && a.position.x < 300.);
}

#[test]
fn airborne_input_waits_for_descent_and_the_saved_click_point() {
    for scroll in [false, true] {
        let mut sim = new(0);
        let mut a = ticks(&mut sim, sample(1500.), 6);
        assert_eq!(a.behaviour, Fly);
        let mut landed = false;
        let expected = if scroll { Behaviour::Scratch } else { Click };
        for i in 0..60 {
            let before = a;
            a = ticks(
                &mut sim,
                Input {
                    pressed: Buttons(u8::from(!scroll && i == 0)),
                    scroll: if scroll && i == 0 { 1. } else { 0. },
                    ..sample(if i == 0 || scroll { 1500. } else { 900. })
                },
                1,
            );
            assert!(before.height - a.height <= 11.01);
            landed |= a.behaviour == Land;
            if a.behaviour == expected {
                break;
            }
        }
        assert_eq!(a.behaviour, expected);
        assert!(landed && (a.aim.x - 1500.).abs() < 0.01);
    }
}

#[test]
fn moving_toward_the_feet_never_pushes_a_stationary_pose() {
    let mut sim = new(0);
    let mut prev = pose(&sim);
    for i in 1..30 {
        let a = ticks(
            &mut sim,
            Input {
                dt: 1. / 60.,
                ..sample(200. - 8. * i as f32)
            },
            1,
        );
        let movement = (a.position.x - prev.position.x).abs();
        if movement > 0. {
            assert!(matches!(a.behaviour, Walk | Run));
            assert!((movement * 60. - a.speed).abs() < 0.001);
            assert!(movement <= 8.01);
        }
        prev = a;
    }
}

#[test]
fn an_invalid_sample_keeps_the_last_good_target() {
    let mut sim = new(0);
    assert_eq!(
        ticks(&mut sim, sample(f32::NAN), 1).aim,
        sample(200.).pointer
    );
}

#[test]
fn the_blend_after_a_click_stays_fast_then_returns_to_quiet_watch() {
    let mut sim = new(0);
    let mut input = sample(200.);
    input.dt = 1. / 60.;
    sim.step(&Input {
        pressed: Buttons(1),
        ..input
    });
    assert_eq!(pose(&sim).behaviour, Click);
    for _ in 0..20 {
        let step = sim.step(&input);
        if pose(&sim).behaviour == Watch {
            assert_eq!(step.next_in, 1. / 60.);
            ticks(&mut sim, input, 8);
            assert_eq!(sim.step(&input).next_in, 1. / 30.);
            return;
        }
    }
    panic!("never returned to watch")
}
