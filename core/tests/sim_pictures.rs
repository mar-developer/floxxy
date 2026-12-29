use floxxy_core::*;

fn screen(x: f32, y: f32, units: f32, pixels: f32) -> Screen {
    Screen {
        frame: Rect {
            x,
            y,
            w: 800.,
            h: 600.,
        },
        units_per_point: units,
        pixels_per_unit: pixels,
    }
}

fn sample(x: f32, y: f32, screens: &[Screen]) -> Input<'_> {
    Input {
        pointer: Point { x, y },
        dt: 0.05,
        screens,
        ..Input::default()
    }
}

fn check_frame(sim: &Sim, screens: &[Screen]) {
    let covered = |p: Point| {
        screens.is_empty()
            || screens.iter().any(|s| {
                let r = s.frame;
                (r.x..r.x + r.w).contains(&p.x) && (r.y..r.y + r.h).contains(&p.y)
            })
    };
    for a in sim.animations() {
        assert!(
            [
                a.position.x,
                a.position.y,
                a.aim.x,
                a.aim.y,
                a.facing,
                a.speed,
                a.height,
                a.phase
            ]
            .into_iter()
            .all(f32::is_finite),
            "{a:?}"
        );
        assert!((0. ..=1.).contains(&a.phase) && a.height >= 0.);
        assert!(covered(a.position), "{a:?}");
    }
    for i in 0..sim.picture_count() {
        let p = sim.picture(i);
        assert!([p.x, p.y, p.w, p.h].into_iter().all(f32::is_finite));
        let centre = Point {
            x: p.x + p.w / 2.,
            y: p.y + p.h / 2.,
        };
        if let Some(a) = sim.animations().find(|a| a.id == p.id) {
            // The rig needs more margin above the feet than below them.
            // The grounded point must remain inside the window on the screen.
            let density = p.height_px as f32 / p.h;
            assert!((p.x + (p.width_px / 2) as f32 / density - a.position.x).abs() < 0.001);
            assert!(
                (p.y + (0.72 * p.height_px as f32).round() / density - a.position.y).abs() < 0.001
            );
        } else {
            assert!(covered(centre), "{centre:?}");
        }
        assert_eq!(p.pixels.len(), (p.width_px * p.height_px * 4) as usize);
    }
}

#[test]
fn crosses_gaps_and_changes_scale_on_the_screen_under_its_feet() {
    let screens = [
        screen(0., 0., 1., 2.),
        screen(-800., -700., 1.5, 1.),
        screen(1000., 200., 2., 1.),
    ];
    let mut sim = Sim::new(Config::default());
    sim.step(&sample(350., 300., &screens));
    let w = sim.picture(0).w;
    assert_eq!(sim.picture(0).width_px as f32, w * 2.);
    for (x, y, expected) in [(-600., -330., 1.5), (1550., 530., 2.), (250., 260., 1.)] {
        for _ in 0..65 {
            sim.step(&sample(x, y, &screens));
            check_frame(&sim, &screens);
        }
        let p = sim.picture(0);
        assert_eq!(p.w, w * expected);
        assert_eq!(
            p.width_px as f32,
            w * if expected == 1. { 2. } else { expected }
        );
        let a = sim.animations().next().unwrap();
        assert!((a.position.x - x).abs() < 90. && (a.position.y - y).abs() < 90.);
    }
    let only = &screens[1..2];
    sim.step(&sample(-215., -240., only));
    check_frame(&sim, only);
}

#[test]
fn avoids_the_pointer_at_corners_and_when_it_passes_through_the_feet() {
    let screens = [screen(0., 0., 1., 1.)];
    for (x, y) in [(0., 0.), (799., 0.), (0., 599.), (799., 599.)] {
        let mut sim = Sim::new(Config::default());
        let mut input = sample(x, y, &screens);
        for _ in 0..4 {
            sim.step(&input);
            check_frame(&sim, &screens);
            let position = sim.animations().next().unwrap().position;
            assert_ne!(position, input.pointer);
            input.pointer = position;
        }
    }
}

#[test]
fn pixels_are_premultiplied_and_changed_tracks_content_even_if_the_window_moves() {
    let mut rgba = Sim::new(Config::default());
    let mut bgra = Sim::new(Config {
        pixel_order: PixelOrder::Bgra,
        ..Config::default()
    });
    for x in [300., 305., 310., 310.] {
        let input = Input {
            held: Buttons(1),
            ..sample(x, 100., &[])
        };
        let old = (rgba.picture_count() > 0)
            .then(|| (rgba.picture(0).x, rgba.picture(0).pixels.to_vec()));
        rgba.step(&input);
        bgra.step(&input);
        let p = rgba.picture(0);
        let q = bgra.picture(0);
        assert_eq!(p.changed, q.changed);
        if let Some((left, bytes)) = old {
            assert_eq!(p.changed, bytes != p.pixels);
            if x == 310. && left != p.x {
                assert!(!p.changed);
            }
        } else {
            assert!(p.changed);
        }
        assert!(p.pixels.as_chunks::<4>().0.iter().any(|v| v[3] == 0));
        assert!(p.pixels.as_chunks::<4>().0.iter().any(|v| v[3] == 255));
        for (a, b) in p
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .zip(q.pixels.as_chunks::<4>().0.iter())
        {
            assert_eq!(*a, [b[2], b[1], b[0], b[3]]);
            assert!(a[..3].iter().all(|v| *v <= a[3]));
        }
    }
    let mut sizes = vec![];
    for size in [Size::Small, Size::Medium, Size::Large] {
        rgba.set_size(size);
        rgba.step(&sample(500., 100., &[]));
        sizes.push(rgba.picture(0).w);
        assert!(rgba.picture(0).changed);
    }
    assert!(sizes[0] < sizes[1] && sizes[1] < sizes[2]);
}

#[test]
fn catalogs_and_looping_previews_are_stable() {
    let mut sim = Sim::new(Config::default());
    let names = [
        "Ruby", "Rusty", "Penny", "Pearl", "Duke", "Dot", "Olive", "Onyx", "Pepper", "Mochi",
        "Biscuit", "Puff",
    ];
    assert_eq!(Sim::catalog().len(), chickens().len());
    let data = chickens();
    assert!(Sim::catalog().len() >= names.len());
    assert!(
        Sim::catalog()
            .iter()
            .zip(names)
            .all(|(info, name)| info.name == name)
    );
    assert_eq!(sim.chicken(), ChickenId(0));
    for (i, c) in Sim::catalog().iter().enumerate() {
        assert_eq!(c.id.0 as usize, i);
        assert_eq!(c.name, data[i].name);
        assert_eq!(c.body, data[i].body);
        assert_eq!(c.breed, data[i].breed);
        sim.set_chicken(c.id);
        sim.set_chicken(ChickenId(u16::MAX));
        assert_eq!(sim.chicken(), c.id);
        let preview_at = |time| preview(c.id, time, 64, PixelOrder::Rgba);
        assert_eq!(preview_at(0.).len(), 64 * 64 * 4);
        assert_eq!(preview_at(0.), preview_at(4.));
        assert_ne!(preview_at(0.), preview_at(1.));
    }
}

#[test]
fn identical_scripts_replay_poses_cues_and_every_pixel() {
    let config = Config {
        seed: 100,
        pixel_order: PixelOrder::Rgba,
    };
    let (mut a, mut b) = (Sim::new(config), Sim::new(config));
    let screens = [screen(-800., 0., 1., 1.), screen(0., 0., 1.25, 1.)];
    // FNV-1a over the packed frames also compares the two CI hosts against
    // the same reference, including window padding and separate effects.
    let mut checksum = 0xcbf29ce484222325_u64;
    for i in 0..120 {
        let mut input = sample(
            ((i * 113) % 1433 - 700) as f32,
            (i * 43 % 600) as f32,
            &screens,
        );
        input.dt = [0.04, 0.08, 0.02][i as usize % 3];
        input.pressed = Buttons(u8::from((50..54).contains(&i)));
        assert_eq!(a.step(&input), b.step(&input));
        check_frame(&a, &screens);
        assert!(a.animations().eq(b.animations()));
        assert_eq!(a.picture_count(), b.picture_count());
        for index in 0..a.picture_count() {
            assert_eq!(a.picture(index), b.picture(index));
            for &byte in a.picture(index).pixels {
                checksum = (checksum ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
        loop {
            let cue = a.take_cue();
            assert_eq!(cue, b.take_cue());
            if cue.is_none() {
                break;
            }
        }
    }
    println!("rapid reversals {checksum:x}");
    assert_eq!(checksum, 0xa5f0c906af3fe125);
}

#[test]
fn clamps_time_and_keeps_malformed_samples_finite() {
    let mut a = Sim::new(Config::default());
    let mut b = Sim::new(Config::default());
    for (dt, clamped) in [
        (0., 0.),
        (-1., 0.),
        (1., 0.1),
        (f32::NAN, 0.),
        (f32::INFINITY, 0.1),
    ] {
        let input = sample(780. * clamped * 10., 110., &[]);
        a.step(&Input { dt, ..input });
        b.step(&Input {
            dt: clamped,
            ..input
        });
        assert!(a.animations().eq(b.animations()));
        check_frame(&a, &[]);
    }
    let screens = [
        screen(f32::NAN, 0., 1., 1.),
        screen(0., 0., f32::MAX, f32::NAN),
    ];
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, 0.] {
        a.step(&Input {
            dt: value,
            scroll: value,
            ..sample(value, value, &screens)
        });
        check_frame(&a, &screens);
    }
}
