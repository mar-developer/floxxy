//! Pixel contract for a full day in miniature. To renew after inspecting the
//! studio loops, compare the printed hashes with a second build first.
use floxxy_core::{Behaviour::*, *};

fn record(hash: &mut u64, bytes: &[u8]) {
    for &byte in bytes {
        *hash = (*hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
}

fn script(id: ChickenId) -> u64 {
    let mut sim = Sim::new(Config::default());
    sim.set_chicken(id);
    sim.set_quick_rest(true);
    sim.set_size(Size::Small);
    let mut seen = Vec::new();
    let mut egg = false;
    let mut feathers = false;
    let mut hash = 0xcbf29ce484222325u64;
    let mut input = Input {
        dt: 0.05,
        ..Input::default()
    };
    let mut frame = |sample: &Input| {
        let step = sim.step(sample);
        record(&mut hash, &step.next_in.to_le_bytes());
        let a = *sim.animations().next().unwrap();
        record(&mut hash, &a.id.to_le_bytes());
        record(&mut hash, &a.chicken.0.to_le_bytes());
        record(&mut hash, &[a.behaviour as u8, a.scratch_direction as u8]);
        for value in [
            a.position.x,
            a.position.y,
            a.facing,
            a.height,
            a.phase,
            a.speed,
            a.aim.x,
            a.aim.y,
        ] {
            record(&mut hash, &value.to_le_bytes());
        }
        while let Some(cue) = sim.take_cue() {
            record(&mut hash, &[cue.sound as u8]);
            record(&mut hash, &cue.gain.to_le_bytes());
        }
        record(&mut hash, &[255, sim.picture_count() as u8]);
        if !seen.contains(&a.behaviour) {
            seen.push(a.behaviour);
        }
        for i in 0..sim.picture_count() {
            let p = sim.picture(i);
            for field in [p.id, p.width_px, p.height_px] {
                record(&mut hash, &field.to_le_bytes());
            }
            for value in [p.x, p.y, p.w, p.h] {
                record(&mut hash, &value.to_le_bytes());
            }
            record(&mut hash, &[p.changed as u8]);
            if p.id != a.id {
                egg |= a.behaviour == Sleep;
                feathers |= a.behaviour == Startle;
            }
            assert!(!p.pixels.is_empty());
            let width = p.width_px as usize;
            let last = width - 1;
            for (j, rgba) in p.pixels.as_chunks::<4>().0.iter().enumerate() {
                if j < width || j / width == last || j % width == 0 || j % width == last {
                    assert!(rgba[3] < 8, "cut image {i} {a:?}");
                }
                record(&mut hash, rgba);
            }
        }
        (a, hash)
    };
    let mut a = frame(&input).0;
    for _ in 0..5 {
        input.pointer.x = a.position.x + 78.;
        a = frame(&input).0;
    }
    for _ in 0..96 {
        input.pointer.x = a.position.x + 260.;
        a = frame(&input).0;
    }
    input.pointer = Point {
        x: a.position.x - 800.,
        y: 300.,
    };
    for _ in 0..40 {
        frame(&input);
    }
    input.pressed = Buttons(1);
    for _ in 0..4 {
        frame(&input);
    }
    input.pressed = Buttons(0);
    for _ in 0..14 {
        frame(&input);
    }
    for sign in [1., -1.] {
        input.scroll = sign;
        frame(&input);
        input.scroll = 0.;
        for _ in 0..8 {
            frame(&input);
        }
    }
    input.held = Buttons(1);
    for _ in 0..10 {
        input.pointer.x += 6.;
        frame(&input);
    }
    input.held = Buttons(0);
    input.dt = 0.1;
    // Include the repeating breath, every picture and every cue
    // through the last full second before an egg can appear.
    let before_egg = match id.0 {
        0 => Some(0x7da75257d45b0081),
        3 => Some(0x3647d83a617e221b),
        6 => Some(0x86ae9e07a17c94d4),
        9 => Some(0xd8146e263d1aaf30),
        _ => None,
    };
    let body = Sim::catalog()[id.0 as usize].body;
    for i in 0..if body == Body::Hen { 450 } else { 361 } {
        let (_, value) = frame(&input);
        if i == 309
            && let Some(expected) = before_egg
        {
            assert_eq!(value, expected);
        }
    }
    input.pointer.y -= 53.;
    for _ in 0..11 {
        frame(&input);
    }
    for expected in [
        Watch,
        Walk,
        Run,
        Fly,
        Land,
        Peck,
        Click,
        Startle,
        Behaviour::Scratch,
        Drag,
        Look,
        Forage,
        Settle,
        Sleep,
    ] {
        assert!(seen.contains(&expected), "{id:?} missed {expected:?}");
    }
    assert!(feathers);
    assert_eq!(egg, body == Body::Hen);
    assert_eq!(seen.contains(&Crow), body == Body::Rooster);
    assert_eq!(seen.contains(&Stumble), body == Body::Chick);
    hash
}

// Follow a reverse takeoff through an uneven seam, double-click,
// then move onto a high-DPI screen. The desktop apps use different orders.
fn monitors(id: ChickenId) -> u64 {
    let screen = |x, y, w, h, units, pixels| Screen {
        frame: Rect { x, y, w, h },
        units_per_point: units,
        pixels_per_unit: pixels,
    };
    let screens = [
        screen(-1000., -300., 1000., 700., 1.25, 1.),
        screen(0., -900., 1600., 1300., 1., 2.),
    ];
    let mut sim = Sim::new(Config {
        seed: 53,
        pixel_order: PixelOrder::Bgra,
    });
    sim.set_chicken(id);
    sim.set_size(Size::Large);
    let mut hash = 0xcbf29ce484222325;
    for n in 0..58 {
        let mut high = screens;
        high[1].units_per_point = 5.;
        high[1].pixels_per_unit = 1.;
        let pointer = if n == 0 {
            Point { x: -480., y: -275. }
        } else {
            Point { x: 220., y: -820. }
        };
        let step = sim.step(&Input {
            screens: if n < 56 { &screens } else { &high },
            pointer,
            dt: 0.05,
            pressed: Buttons(u8::from(n == 42 || n == 44)),
            ..Input::default()
        });
        let a = sim.animations().next().unwrap();
        let p = sim.picture(0);
        for f in [
            step.next_in,
            a.position.x,
            a.position.y,
            a.facing,
            a.height,
            a.phase,
            p.x,
            p.y,
            p.w,
            p.h,
        ] {
            record(&mut hash, &f.to_le_bytes());
        }
        record(&mut hash, &[a.behaviour as u8, p.changed as u8]);
        record(&mut hash, &p.width_px.to_le_bytes());
        record(&mut hash, p.pixels);
        assert!(p.pixels.as_chunks::<4>().0.iter().any(|px| px[3] > 0));
    }
    hash
}

// A new breed extends the catalog without moving the released prefix.
pub const EXPECTED: &[(u64, u64)] = &[
    (0xb935505d3f05613a, 0x7bd126c9473141d2),
    (0x570080a27547f42f, 0x8e7ccfd5397bed29),
    (0xa2cbad19f27f1ac7, 0x3d6302d7931c3c39),
    (0x1aa6975b11e80e72, 0x9f87b7b42eae8813),
    (0xf66278efc1e259e9, 0x5adde6b661b49c8a),
    (0xac8926074430b7c1, 0x1b011a32aa689ce1),
    (0x4f1a6aa781510350, 0xa25e0114d6d5b8f5),
    (0x1f94e948931240c5, 0x91e3c93c2d4e747b),
    (0x5e98a55b81597c9b, 0xb99f3440c8519839),
    (0x7929baaba0fb05ea, 0x930ac6d16e9cbc1b),
    (0xb235287fdfe1a911, 0x2c9ea0a8330a9c6a),
    (0x192f0fa9f3838d6a, 0x54c1b9391e4374d5),
];

pub fn hashes() -> Vec<(u64, u64)> {
    Sim::catalog()
        .iter()
        .take(EXPECTED.len())
        .map(|c| (script(c.id), monitors(c.id)))
        .collect()
}

#[test]
fn complete_chases_and_mixed_screens() {
    let hashes = hashes();
    println!("motion references {hashes:x?}");
    assert_eq!(hashes, EXPECTED);
}

#[test]
fn invalid_dimensions_and_extreme_screen_scales_are_bounded() {
    for side in [0, 1025, u32::MAX] {
        assert!(preview(ChickenId(0), 0., side, PixelOrder::Rgba).is_empty());
    }
    let mut sim = Sim::new(Config::default());
    for scale in [100., -1., f32::NAN, f32::INFINITY, 0.] {
        sim.step(&Input {
            screens: &[Screen {
                frame: Rect {
                    x: -300.,
                    y: -100.,
                    w: 800.,
                    h: 600.,
                },
                units_per_point: 1.,
                pixels_per_unit: scale,
            }],
            ..Input::default()
        });
        assert!(sim.picture_count() == 0 || sim.picture(0).pixels.is_empty());
    }
}
