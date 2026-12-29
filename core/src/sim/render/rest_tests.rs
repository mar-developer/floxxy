use super::*;
use crate::sim::tuning::{BREATH_FRAMES, LETTER_HZ};
use crate::sim::{Behaviour, Config, Input, Rect, Screen, Sim, Size};

// Skip drawing the approach and begin with an empty cache.
fn at_rest(pair: bool) -> Sim {
    let mut sim = Sim::new(Config {
        pixel_order: PixelOrder::Bgra,
        ..Config::default()
    });
    sim.set_quick_rest(pair);
    sim.rest.again = f32::INFINITY; // Isolate the first pair throughout a warm minute.
    if !pair {
        // Isolate the sleeping hen for a full minute without an egg or hatch.
        sim.rest.egg = f32::INFINITY;
    }
    for _ in 0..if pair { 450 } else { 550 } {
        sim.step(&input(&[screen(0.)]));
    }
    sim
}

#[test]
fn a_minute_of_sleep_reuses_one_breath_for_each_bird() {
    for count in [1, 2, 4] {
        let mut sim = if count == 4 {
            let mut family = Sim::new(Config::default());
            family.set_quick_rest(true);
            for _ in 0..900 {
                family.step(&input(&[screen(0.)]));
            }
            family
        } else {
            at_rest(count == 2)
        };
        let mut input = Input {
            dt: 1. / LETTER_HZ,
            ..Input::default()
        };
        for _ in 0..=BREATH_FRAMES {
            sim.step(&input);
        }
        assert_eq!(sim.picture_count(), count);
        let start = sim.images.iter().map(|image| image.draws).sum::<usize>();
        let mut changes = 0;
        for _ in 0..60 * LETTER_HZ as usize {
            let step = sim.step(&input);
            assert_eq!(step.next_in, 1. / LETTER_HZ);
            assert!(sim.animations().all(|a| a.behaviour == Behaviour::Sleep));
            changes += usize::from(sim.picture(0).changed);
        }
        let end = sim.images.iter().map(|image| image.draws).sum::<usize>();
        assert_eq!(end, start);
        assert_eq!(changes, 60 * LETTER_HZ as usize);
        let id = sim.animations().next().unwrap().id;
        let hen = |s: &Sim| s.images.iter().find(|i| i.id == id).unwrap().draws;
        let before = hen(&sim);
        input.pointer.x += 320.;
        input.dt = 1. / 60.;
        sim.step(&input);
        let woken = sim.images.iter().find(|i| i.id == id).unwrap();
        assert_eq!(hen(&sim), before + 1);
        assert!(woken.changed);
        assert_eq!(woken.frames.count(), 1);
    }
}

#[test]
fn sleep_keeps_the_slow_clock_without_room_for_a_stream() {
    let mut sim = Sim::new(Config::default());
    sim.set_quick_rest(true);
    let mut tiny = screen(1.);
    tiny.frame = Rect {
        x: 0.,
        y: 0.,
        w: 5.,
        h: 5.,
    };
    for _ in 0..230 {
        sim.step(&input(&[tiny]));
    }
    for _ in 0..50 {
        assert_eq!(sim.step(&input(&[tiny])).next_in, 0.1);
    }
}

#[test]
fn a_waiting_egg_is_never_drawn_again_until_it_rocks() {
    let mut sim = Sim::new(Config::default());
    sim.set_quick_rest(true);
    let input = input(&[]);
    for _ in 0..330 {
        sim.step(&input);
    }
    let id = sim.animations().next().unwrap().id;
    let draws = |s: &Sim| s.images.iter().find(|i| i.id != id).unwrap().draws;
    let initial = draws(&sim);
    for _ in 0..38 {
        sim.step(&input);
        assert_eq!(draws(&sim), initial);
    }
    for _ in 0..5 {
        sim.step(&input);
    }
    assert!(draws(&sim) > initial);
}

fn input(screens: &[Screen]) -> Input<'_> {
    Input {
        screens,
        dt: 0.1,
        ..Input::default()
    }
}
fn screen(scale: f32) -> Screen {
    Screen {
        frame: Rect {
            x: -1000.,
            y: -1000.,
            w: 2000.,
            h: 2000.,
        },
        units_per_point: 1.,
        pixels_per_unit: scale,
    }
}

#[test]
fn a_new_scale_or_size_replaces_the_stored_breath() {
    let mut sim = at_rest(false);
    for (size, density) in [(Size::Medium, 2.), (Size::Small, 2.), (Size::Small, 1.)] {
        sim.set_size(size);
        sim.step(&input(&[screen(density)]));
        assert!(sim.images[0].frames.count() <= 4);
        if sim.animations().next().unwrap().behaviour != Behaviour::Sleep {
            for _ in 0..550 {
                sim.step(&input(&[screen(0.)]));
            }
        }
        for _ in 0..36 {
            sim.step(&input(&[screen(density)]));
        }
        assert!(sim.images[0].frames.count() > 20);
    }
}

#[test]
fn a_breath_fits_at_three_times_density_and_the_raster_cap() {
    for id in [0, 1, 10, 9] {
        for scale in [3., 10.] {
            let mut sim = Sim::new(Config::default());
            sim.set_chicken(ChickenId(id));
            sim.set_size(Size::Large);
            sim.set_quick_rest(true);
            sim.rest.again = f32::INFINITY;
            for _ in 0..if id == 0 || id == 9 { 450 } else { 230 } {
                sim.step(&input(&[screen(0.)]));
            }
            let screens = [screen(scale)];
            let sample = Input {
                dt: 1. / LETTER_HZ,
                ..input(&screens)
            };
            for _ in 0..=BREATH_FRAMES {
                sim.step(&sample);
            }
            for image in &sim.images {
                assert!(image.frames.bytes() > 0);
                assert!(image.frames.count() <= 36 + BREATH_FRAMES as usize);
                assert!(image.frames.bytes() <= 8 * 1024 * 1024);
                if scale == 10. {
                    assert_eq!(image.side, MAX_SIDE);
                }
            }
            let before = sim.images.iter().map(|i| i.draws).sum::<usize>();
            for _ in 0..BREATH_FRAMES {
                sim.step(&sample);
            }
            assert_eq!(sim.images.iter().map(|i| i.draws).sum::<usize>(), before);
        }
    }
}

#[test]
fn a_parked_hen_reuses_watch_and_peck_at_144_hz() {
    check_watching(Sim::new(Config::default()), 144, 3, 1);
}

#[test]
fn a_parked_hen_and_hatchling_both_reuse_their_pictures_at_60_hz() {
    let mut pair = at_rest(true);
    pair.set_quick_rest(false);
    // Allow the hatchling to finish its first look around between pecks.
    check_watching(pair, 60, 9, 2);
}

fn check_watching(mut sim: Sim, hz: usize, warm_seconds: usize, birds: usize) {
    let screens = [screen(2.)];
    let mut input = input(&screens);
    input.dt = 1. / hz as f32;
    input.pointer.x = 200.;
    for _ in 0..hz * warm_seconds {
        sim.step(&input);
    }
    let draws = |s: &Sim| s.images.iter().map(|i| i.draws).sum::<usize>();
    let before = draws(&sim);
    let mut pecked = false;
    for _ in 0..2 * hz {
        sim.step(&input);
        assert_eq!(sim.picture_count(), birds);
        let hen = sim.animations().next().unwrap();
        assert!(matches!(hen.behaviour, Behaviour::Watch | Behaviour::Peck));
        pecked |= hen.behaviour == Behaviour::Peck;
    }
    assert!(pecked);
    assert_eq!(draws(&sim), before);
}

#[test]
fn a_full_store_can_learn_a_new_watch_loop() {
    let id = ChickenId(0);
    let mut store = frames::Frames::default();
    let place = Place {
        position: Point::default(),
        units: 1.,
        pixels: 1.,
    };
    store.select(id, 1., place, PixelOrder::Rgba, Some(Cycle::Watch));
    let mut pose = rig(id).rest_pose();
    // First exhaust the picture limit, then the byte limit with alternating pixels.
    let mut used: Option<Pose> = None;
    for pixels in [&[1; 4][..], &[1, 1, 1, 1, 2, 2, 2, 2].repeat(2048)] {
        let mut prev = store.count();
        for i in 0..1024 {
            pose.heading = i as f32 / 1024. + if used.is_some() { 1. } else { 0. };
            store.remember(pose, pixels, 0..pixels.len());
            assert!(store.bytes() <= 8 * 1024 * 1024);
            if store.count() < prev {
                break;
            }
            prev = store.count();
        }
        // Only the picture restored in the first pass survives the next eviction.
        assert_eq!(store.count(), 1 + usize::from(used.is_some()));
        if let Some(previous) = used {
            let mut kept = [0; 4];
            assert!(store.restore(previous, &mut kept));
            assert_eq!(kept, [1; 4]);
        }
        used = Some(pose);
        let mut restored = vec![0; pixels.len()];
        assert!(store.restore(pose, &mut restored));
        assert_eq!(restored, pixels);
    }
}

#[test]
fn uneven_refresh_intervals_reuse_parked_and_sleeping_pictures() {
    // Measure seconds nine to eleven, after both birds have finished
    // their first loops but before Daily changes to looking around.
    for hz in [60, 120, 144] {
        for (jitter, dropped, irregular) in [
            (0.001, false, false),
            (0.035, false, false),
            (0.035, true, false),
            (0.035, true, true),
        ] {
            let mut seed = 17_u32;
            let mut pair = at_rest(true);
            pair.set_quick_rest(false);
            let mut sleep = at_rest(true);
            let screens = [screen(if irregular { 2. } else { 1. })];
            let mut sample = input(&screens);
            let draws = |s: &Sim| s.images.iter().map(|i| i.draws).sum::<usize>();
            let mut before = (0, 0);
            for i in 0..11 * hz {
                if i == 9 * hz {
                    before = (draws(&pair), draws(&sleep));
                }
                let variation = if irregular {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    seed as f32 / 2147483648. - 1.
                } else {
                    libm::sinf(1.314 * i as f32)
                };
                sample.dt = (1. + jitter * variation) / hz as f32;
                if dropped && i % 79 == 78 {
                    sample.dt *= 2.;
                }
                sample.pointer.x = 200.;
                pair.step(&sample);
                sample.pointer.x = 0.;
                sleep.step(&sample);
            }
            let fresh = draws(&pair) - before.0;
            let breaths = draws(&sleep) - before.1;
            let limit = if irregular {
                hz / 4
            } else if dropped {
                12
            } else {
                0
            };
            assert!(
                fresh <= limit,
                "{hz} Hz jitter {jitter} dropped {dropped} irregular {irregular}: {fresh} fresh draws"
            );
            assert_eq!(breaths, 0, "{hz} Hz jitter {jitter}");
        }
    }
}

#[test]
fn looking_and_foraging_repeat_with_an_uneven_rest_timer() {
    let mut sim = Sim::new(Config::default());
    let mut sample = input(&[]);
    let mut initial = 0;
    for i in 0..39 * 20 {
        sample.dt = 0.05 * (1. + 0.035 * libm::sinf(1.314 * i as f32));
        sim.step(&sample);
        match i {
            400 | 720 => initial = sim.images[0].draws,
            480 | 779 => {
                let expected = if i == 480 {
                    Behaviour::Look
                } else {
                    Behaviour::Forage
                };
                assert_eq!(sim.animations().next().unwrap().behaviour, expected);
                assert_eq!(sim.images[0].draws, initial);
            }
            _ => {}
        }
    }
}

#[test]
fn oversized_looks_and_forage_skip_storage_until_the_scale_changes() {
    let mut sim = Sim::new(Config::default());
    sim.set_chicken(ChickenId(1));
    sim.set_size(Size::Large);
    for action in [Behaviour::Look, Behaviour::Forage] {
        for _ in 0..400 {
            sim.step(&input(&[screen(0.)]));
            if sim.animations().next().unwrap().behaviour == action {
                break;
            }
        }
        for scale in [3., 2.] {
            for _ in 0..8 {
                sim.step(&input(&[screen(scale)]));
                assert_eq!(sim.animations().next().unwrap().behaviour, action);
                if scale == 3. {
                    assert_eq!(sim.images[0].frames.bytes(), 0);
                }
            }
            if scale == 2. {
                assert!(sim.images[0].frames.count() > 1);
            }
        }
    }
}

#[test]
fn skipping_a_large_look_keeps_ground_pecks_and_long_flat_runs() {
    let id = ChickenId(2);
    let mut store = frames::Frames::default();
    let place = Place {
        position: Point::default(),
        units: 1.,
        pixels: 1.,
    };
    let peck = rig(id).rest_pose();
    let mut look = peck;
    look.head.yaw += 0.4;
    let flat = [7; 4 * 512];
    let busy = [1, 1, 1, 1, 2, 2, 2, 2].repeat(8192);
    store.select(id, 1., place, PixelOrder::Rgba, Some(Cycle::GroundPeck));
    store.remember(peck, &flat, 0..flat.len());
    let bytes = store.bytes();
    store.select(id, 1., place, PixelOrder::Rgba, Some(Cycle::Scan));
    store.remember(look, &busy, 0..busy.len());
    // Even a cheaper sample should no longer restart the oversized loop.
    store.remember(look, &flat, 0..flat.len());
    assert_eq!(store.count(), 1);
    assert_eq!(store.bytes(), bytes);
    store.select(id, 1., place, PixelOrder::Rgba, Some(Cycle::GroundPeck));
    let mut restored = [0; 4 * 512];
    assert!(store.restore(peck, &mut restored));
    assert_eq!(restored, flat);
}

#[test]
fn moving_rest_poses_keep_the_peck_picture_rate() {
    use Behaviour::*;
    for hz in [60, 120] {
        let mut sim = at_rest(true);
        let mut sample = input(&[]);
        sample.pointer.x = 200.;
        sample.dt = 1. / hz as f32;
        let mut moving = [0; 5];
        let mut changed = [0; 5];
        let mut held = 0;
        for _ in 0..24 * hz {
            let wait = sim.step(&sample).next_in;
            let refreshes = (wait * hz as f32).round() as usize;
            for (j, a) in sim.animations().enumerate() {
                let slot = match (j, a.behaviour) {
                    (0, Look) => 0,
                    (0, Forage) => 1,
                    (0, Settle) => 2,
                    (1, Look) => 3,
                    (1, Settle) if a.phase < 1. => 4,
                    (1, Settle) => {
                        held += 1;
                        continue;
                    }
                    _ => continue,
                };
                let image = sim.images.iter().find(|im| im.id == a.id).unwrap();
                moving[slot] += refreshes;
                changed[slot] += usize::from(image.changed);
            }
            sample.dt = refreshes as f32 / hz as f32;
            if sim.animations().all(|a| a.behaviour == Sleep) {
                break;
            }
        }
        assert!(held > 0);
        for (ticks, pictures) in moving.into_iter().zip(changed) {
            assert!(
                ticks > 0 && pictures * hz >= 55 * ticks,
                "{hz} Hz, {pictures} changes in {ticks} refreshes"
            );
        }
    }
}

#[test]
fn a_pecking_hatchling_adds_no_taps() {
    let mut pair = at_rest(true);
    let mut alone = at_rest(true);
    alone.hatchlings.clear();
    let display = [screen(0.)];
    let mut sample = input(&display);
    sample.pointer.x += 100.;
    let mut saw_peck = false;
    let mut taps = 0;
    for _ in 0..180 {
        let sounds = |s: &mut Sim| {
            s.step(&sample);
            std::iter::from_fn(|| s.take_cue())
                .filter(|cue| cue.sound == crate::Sound::Peck)
                .map(|cue| cue.gain)
                .collect::<Vec<_>>()
        };
        let heard = sounds(&mut pair);
        assert_eq!(heard, sounds(&mut alone));
        taps += heard.iter().filter(|&&gain| gain == 0.2).count();
        saw_peck |= pair.animations().nth(1).unwrap().behaviour == Behaviour::Peck;
    }
    assert!(saw_peck && taps > 0);
}

#[test]
fn letters_only_appear_in_sleep_and_vanish_on_wake() {
    for info in Sim::catalog() {
        let mut sim = Sim::new(Config::default());
        sim.set_chicken(info.id);
        sim.set_size(Size::Small);
        sim.set_quick_rest(true);
        for _ in 0..180 {
            sim.step(&input(&[screen(0.)]));
        }
        let mut previous = Vec::new();
        let mut visible = false;
        let mut sample = input(&[]);
        for i in 0..=50 {
            if i == 50 {
                sample.pointer.x += 200.;
            }
            sim.step(&sample);
            let state = sim.animations().next().unwrap().behaviour;
            let image = &sim.images[0];
            let Some((Subject::Chicken(_, bird, _), _)) = image.last else {
                panic!()
            };
            if bird.letters.is_some() {
                assert_eq!(state, Behaviour::Sleep);
                assert!(!sim.bird.as_ref().unwrap().motion.blending());
                visible = true;
            }
            assert_eq!(image.changed, previous != image.pixels);
            previous.clone_from(&image.pixels);
        }
        assert!(visible);
        assert_ne!(sim.animations().next().unwrap().behaviour, Behaviour::Sleep);
    }
}

#[test]
fn visible_trails_hold_through_laying_hatching_and_a_second_sleep() {
    use Behaviour::*;
    for quick in [false, true] {
        for size in [Size::Small, Size::Medium, Size::Large] {
            for direction in 0..8 {
                let mut sim = Sim::new(Config::default());
                sim.set_size(size);
                sim.set_quick_rest(quick);
                let wake = ((sim.rest.egg + sim.rest.hatch + 7.5) * 10.) as usize;
                let sleep = (sim.rest.sleep * 10.) as usize;
                let mut last: [Option<Letters>; 2] = [None; 2];
                let mut laid = false;
                let mut walking = false;
                let mut tucking = false;
                let mut visible = [[false; 2]; 2];
                let mut woke = false;
                for i in 0..wake + sleep + 60 {
                    let x = if i == 0 || i >= wake { 250. } else { -70. };
                    // Skip rasterizing the approach and the early part of each rest.
                    let since_move = if i >= wake { i - wake } else { i };
                    let density = if i == wake || since_move + 5 >= sleep {
                        0.25
                    } else {
                        0.
                    };
                    sim.step(&Input {
                        pointer: Point::default().offset(
                            Point::heading(direction as f32 * std::f32::consts::FRAC_PI_4),
                            x,
                        ),
                        ..input(&[screen(density)])
                    });
                    laid |= sim.egg.is_some();
                    let hen = sim.bird.as_ref().unwrap();
                    let chick = sim.hatchlings.first().map(|h| &h.bird);
                    if let Some(b) = chick {
                        walking |= i < wake && matches!(b.pose.behaviour, Walk | Run);
                        tucking |= i < wake && b.pose.behaviour == Settle;
                    }
                    woke |= i >= wake && hen.pose.behaviour != Sleep;
                    if density == 0. {
                        continue;
                    }
                    for (j, bird) in [Some(hen), chick].into_iter().flatten().enumerate() {
                        let image = sim.images.iter().find(|im| im.id == bird.pose.id).unwrap();
                        let Some((Subject::Chicken(_, picture, height), _)) = image.last else {
                            panic!("missing bird picture")
                        };
                        visible[usize::from(i >= wake)][j] |= picture.letters.is_some();
                        if hen.pose.behaviour == Sleep && bird.motion.sleep_tick.is_some() {
                            for letter in last[j].into_iter().flatten().flatten() {
                                letter.assert_continues(picture.letters, height);
                            }
                        }
                        last[j] = picture.letters;
                    }
                }
                assert!(
                    laid && walking && tucking && woke && visible == [[true; 2]; 2],
                    "{laid} {walking} {tucking} {woke} {visible:?}"
                );
            }
        }
    }
}
