//! The app sees one simulation with stable pictures in back-to-front order.
use floxxy_core::{Behaviour::*, *};

fn wait(sim: &mut Sim, ticks: usize) {
    for _ in 0..ticks {
        sim.step(&Input {
            dt: 0.1,
            ..Input::default()
        });
    }
}

fn quick(id: ChickenId) -> Sim {
    let mut sim = Sim::new(Config::default());
    sim.set_chicken(id);
    sim.set_quick_rest(true);
    sim
}

fn picture(sim: &Sim, id: u32) -> Picture<'_> {
    (0..sim.picture_count())
        .map(|i| sim.picture(i))
        .find(|p| p.id == id)
        .unwrap()
}

#[test]
fn only_hens_lay_and_the_hatchling_is_the_chick_of_that_breed() {
    for info in Sim::catalog() {
        let mut sim = quick(info.id);
        wait(&mut sim, 435);
        if info.body != Body::Hen {
            assert_eq!(sim.picture_count(), 1);
            assert_eq!(sim.animations().len(), 1);
            assert!(!std::iter::from_fn(|| sim.take_cue()).any(|c| c.sound == Sound::EggPop));
            continue;
        }
        let hatchling = *sim.animations().nth(1).unwrap();
        let chick = &Sim::catalog()[hatchling.chicken.0 as usize];
        assert_eq!(chick.breed, info.breed);
        assert_eq!(chick.body, Body::Chick);
        assert_eq!(
            chick.name,
            match info.name {
                "Ruby" => "Penny",
                "Pearl" => "Dot",
                "Olive" => "Pepper",
                "Mochi" => "Puff",
                _ => chick.name,
            }
        );
        assert_eq!(hatchling.behaviour, Sleep);
    }
}

#[test]
fn resizing_keeps_the_egg_or_hatchling_but_hiding_and_switching_remove_it() {
    for time in [330, 405, 440] {
        for pause in [false, true] {
            let mut sim = quick(ChickenId(0));
            wait(&mut sim, time);
            let hen = sim.animations().next().unwrap().id;
            let sizes: Vec<_> = (0..sim.picture_count())
                .map(|i| sim.picture(i))
                .map(|p| (p.id, p.w))
                .collect();
            assert_eq!(sizes.len(), if time == 405 { 3 } else { 2 });
            sim.set_size(Size::Large);
            sim.set_chicken(ChickenId(0));
            wait(&mut sim, 1);
            for (id, w) in sizes {
                assert!(picture(&sim, id).w > w);
            }
            if pause {
                sim.set_paused(true);
                wait(&mut sim, 50);
                assert_eq!(sim.picture_count(), 0);
                sim.set_paused(false);
            } else {
                sim.set_chicken(ChickenId(3));
            }
            wait(&mut sim, 1);
            assert_eq!(sim.picture_count(), 1);
            assert_eq!(sim.animations().len(), 1);
            assert_eq!(sim.picture(0).id == hen, pause);
        }
    }
}

#[test]
fn an_egg_stays_where_it_rolled_even_when_the_hen_leaves() {
    let mut sim = quick(ChickenId(0));
    wait(&mut sim, 330);
    let egg = sim.picture(1);
    let (id, x, y) = (egg.id, egg.x, egg.y);
    let input = Input {
        dt: 0.1,
        pointer: Point { x: 1800., y: -30. },
        ..Input::default()
    };
    while sim.animations().len() == 1 {
        let p = picture(&sim, id);
        assert_eq!((p.x, p.y), (x, y));
        sim.step(&input);
    }
    let newborn = *sim.animations().nth(1).unwrap();
    assert!(newborn.position.x < 0.);
    let mut flew = false;
    for _ in 0..60 {
        sim.step(&input);
        let mut pair = sim.animations();
        let hen = pair.next().unwrap();
        let hatchling = pair.next().unwrap();
        flew |= hatchling.behaviour == Fly;
        assert_eq!(hatchling.id, newborn.id);
        if hatchling.position.y != hen.position.y {
            assert_eq!(
                sim.picture(0).id == hen.id,
                hen.position.y < hatchling.position.y
            );
        }
    }
    assert!(flew);
    assert!(sim.animations().nth(1).unwrap().position.x > 1650.);
}

/// Lay one egg on everyday timing and return the picture's id.
fn laid(id: ChickenId) -> (Sim, u32) {
    let mut sim = Sim::new(Config::default());
    sim.set_chicken(id);
    wait(&mut sim, 590);
    while sim.picture_count() == 1 {
        wait(&mut sim, 1);
    }
    let egg = sim.picture(1).id;
    (sim, egg)
}

/// Seconds until the egg hatches while the pointer does what it is told.
fn hatching(sim: &mut Sim, mut pointer: impl FnMut(f32) -> Point) -> f32 {
    let mut ticks = 0_u16;
    while sim.animations().len() == 1 {
        assert!(ticks < 4000, "never hatched");
        let time = f32::from(ticks) / 60.;
        sim.step(&Input {
            dt: 1. / 60.,
            pointer: pointer(time),
            ..Input::default()
        });
        ticks += 1;
    }
    f32::from(ticks) / 60.
}

#[test]
fn an_egg_hatches_soon_after_the_hen_leaves_it() {
    for info in Sim::catalog().iter().filter(|i| i.body == Body::Hen) {
        let (mut sim, _) = laid(info.id);
        let seconds = hatching(&mut sim, |time| Point {
            x: 900. * libm::sinf(time * 2.),
            y: 400. * libm::sinf(time * 3.),
        });
        assert!((5. ..6.).contains(&seconds), "{}: {seconds} s", info.name);
        // The chick goes after her, and keeps up once she rests.
        let goal = Point { x: 600., y: 200. };
        for _ in 0..600 {
            sim.step(&Input {
                dt: 1. / 60.,
                pointer: goal,
                ..Input::default()
            });
        }
        let mut pair = sim.animations();
        let (hen, chick) = (pair.next().unwrap(), pair.next().unwrap());
        assert!(
            distance(hen.position, chick.position) < 160.,
            "{}",
            info.name
        );
    }
}

#[test]
fn a_hen_that_only_wakes_leaves_her_egg_its_full_minute() {
    let (mut sim, egg) = laid(ChickenId(0));
    for tick in 0..590 {
        sim.step(&Input {
            dt: 0.1,
            scroll: if tick % 50 == 0 { 1. } else { 0. },
            ..Input::default()
        });
        assert_eq!(picture(&sim, egg).id, egg);
        assert_eq!(sim.animations().len(), 1, "after {tick} ticks");
    }
    wait(&mut sim, 15);
    assert_eq!(sim.animations().len(), 2);
}

#[test]
fn leaving_an_egg_about_to_hatch_does_not_hold_it_up() {
    let (mut sim, _) = laid(ChickenId(0));
    wait(&mut sim, 580);
    let seconds = hatching(&mut sim, |_| Point { x: 1800., y: -30. });
    assert!(seconds < 2.5, "{seconds} s");
}

fn distance(a: Point, b: Point) -> f32 {
    libm::hypotf(a.x - b.x, a.y - b.y)
}

#[test]
fn the_hatchling_keeps_up_on_its_own_feet() {
    let mut sim = quick(ChickenId(0));
    wait(&mut sim, 440);
    let mut prev = *sim.animations().nth(1).unwrap();
    let mut seen = Vec::new();
    let mut both_jumped = false;
    let mut followed_drag = false;
    let mut cheeps = 0;
    let mut x = 0.;
    let mut hen_seen = Vec::new();
    while sim.take_cue().is_some() {}
    for (frames, speed, jump, held) in [
        (180, 85., 0., false),
        (360, 245., 0., false),
        (175, 0., 0., false),
        (265, 0., 1200., false),
        (180, 205., 0., true),
        (240, 0., 0., false),
        (1380, 0., 0., false),
        (260, 0., -750., false),
    ] {
        x += jump;
        for n in 0..frames {
            x += speed / 60.;
            let input = Input {
                dt: 1. / 60.,
                pointer: Point { x, y: 0. },
                held: Buttons(held.into()),
                pressed: Buttons(
                    (frames == 240 && [0, 5, 10, 15].contains(&n) || held && n == 0).into(),
                ),
                scroll: if frames == 175 && n == 80 { 1. } else { 0. },
                ..Input::default()
            };
            sim.step(&input);
            while let Some(cue) = sim.take_cue() {
                cheeps += usize::from(cue.sound == Sound::Cheep);
            }
            let mut pair = sim.animations();
            let hen = *pair.next().unwrap();
            let hatchling = *pair.next().unwrap();
            assert_eq!(hatchling.id, prev.id);
            assert!(distance(prev.position, hatchling.position) <= 1150. / 60. + 0.01);
            assert!(
                distance(input.pointer, hatchling.position) > 18.,
                "{hen:?} {hatchling:?}"
            );
            // Include wings and the shadow, even in flight.
            let p = picture(&sim, hatchling.id);
            let px = (input.pointer.x - p.x) as i32;
            let py = (input.pointer.y - p.y) as i32;
            if (0..p.width_px as i32).contains(&px) && (0..p.height_px as i32).contains(&py) {
                let offset = 4 * (py as usize * p.width_px as usize + px as usize);
                assert_eq!(p.pixels[offset + 3], 0, "{hen:?} {hatchling:?}");
            }
            if n == 0 && frames == 260 {
                assert_ne!(hen.behaviour, Sleep);
                assert_eq!(hatchling.behaviour, Sleep);
            }
            if !seen.contains(&hatchling.behaviour) {
                seen.push(hatchling.behaviour);
            }
            if !hen_seen.contains(&hen.behaviour) {
                hen_seen.push(hen.behaviour);
            }
            both_jumped |= hen.behaviour == Startle && hatchling.behaviour == Startle;
            followed_drag |= hen.behaviour == Drag && hatchling.behaviour == Run;
            if n + 1 == frames && speed == 0. {
                assert!(
                    distance(hen.position, hatchling.position) <= 60.,
                    "{hen:?} {hatchling:?}"
                );
                assert!(
                    (hen.position.x - input.pointer.x) * (hatchling.position.x - hen.position.x)
                        > 0.
                );
            }
            prev = hatchling;
        }
    }
    for state in [
        Walk, Run, Stumble, Fly, Land, Peck, Look, Settle, Sleep, Startle,
    ] {
        assert!(seen.contains(&state), "{state:?} missing from {seen:?}");
    }
    for state in [Click, Drag, Behaviour::Scratch] {
        assert!(
            hen_seen.contains(&state) && !seen.contains(&state),
            "{state:?} {hen_seen:?}"
        );
    }
    assert!(both_jumped && followed_drag);
    assert!(cheeps <= 2);
}
