//! One module can run independent chases. JS consumes each picture and cue
//! before the next step. Nothing in here owns a clock or a browser resource.
use floxxy_core::*;
use std::cell::RefCell;
use std::sync::LazyLock;

thread_local! {
    static SIMS: RefCell<Vec<Sim>> = const { RefCell::new(Vec::new()) };
    static PORTRAIT: RefCell<Drawing> = RefCell::default();
}

#[unsafe(no_mangle)]
pub extern "C" fn launch(seed: u32) -> usize {
    SIMS.with_borrow_mut(|sims| {
        sims.push(quick_chase(seed));
        sims.len() - 1
    })
}

fn quick_chase(seed: u32) -> Sim {
    let mut sim = Sim::new(Config {
        seed: seed.into(),
        ..Config::default()
    });
    sim.set_quick_rest(true);
    sim
}

#[unsafe(no_mangle)]
pub extern "C" fn restart(slot: usize) {
    SIMS.with_borrow_mut(|sims| sims[slot] = quick_chase(0));
}

#[unsafe(no_mangle)]
pub extern "C" fn choose(slot: usize, chicken: u16, large: bool) {
    SIMS.with_borrow_mut(|sims| {
        sims[slot].set_chicken(ChickenId(chicken));
        sims[slot].set_size(if large { Size::Large } else { Size::Medium });
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn step(
    slot: usize,
    dt: f32,
    x: f32,
    y: f32,
    held: u8,
    pressed: u8,
    scroll: f32,
    w: f32,
    h: f32,
    density: f32,
) -> f32 {
    SIMS.with_borrow_mut(|sims| {
        sims[slot]
            .step(&Input {
                dt,
                pointer: Point { x, y },
                held: Buttons(held),
                pressed: Buttons(pressed),
                scroll,
                screens: &[Screen {
                    frame: Rect { x: 0., y: 0., w, h },
                    units_per_point: 1.,
                    pixels_per_unit: density,
                }],
            })
            .next_in
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn count(slot: usize) -> usize {
    SIMS.with_borrow(|sims| sims[slot].picture_count())
}

macro_rules! field {
    ($name:ident, $ty:ty, $field:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(slot: usize, i: usize) -> $ty {
            SIMS.with_borrow(|sims| sims[slot].picture(i).$field)
        }
    };
}
field!(left, f32, x);
field!(top, f32, y);
field!(side, u32, width_px);
field!(width, f32, w);
field!(changed, bool, changed);
field!(id, u32, id);

#[unsafe(no_mangle)]
pub extern "C" fn pixels(slot: usize, i: usize) -> *const u8 {
    SIMS.with_borrow(|sims| sims[slot].picture(i).pixels.as_ptr())
}

// Pictures are depth-sorted. The first one can be a chick or an egg.
#[unsafe(no_mangle)]
pub extern "C" fn leader(slot: usize) -> u32 {
    SIMS.with_borrow(|sims| sims[slot].animations().next().map_or(0, |bird| bird.id))
}

#[unsafe(no_mangle)]
pub extern "C" fn action(slot: usize) -> u8 {
    // Between a new selection and its first step there is no motion yet.
    SIMS.with_borrow(|sims| {
        sims[slot]
            .animations()
            .next()
            .map_or(u8::MAX, |a| a.behaviour as u8)
    })
}

// Return -1 when drained. The gain occupies the low 32 bits, as a lossless float.
#[unsafe(no_mangle)]
pub extern "C" fn take_cue(slot: usize) -> i64 {
    SIMS.with_borrow_mut(|sims| {
        sims[slot].take_cue().map_or(-1, |cue| {
            ((cue.sound as i64) << 32) | i64::from(cue.gain.to_bits())
        })
    })
}

// Build-time labels and stills come from the same catalogue as the live picker.
#[unsafe(no_mangle)]
pub extern "C" fn catalog_count() -> usize {
    Sim::catalog().len()
}

fn label(i: usize, field: u8) -> &'static str {
    let c = Sim::catalog()[i];
    match field {
        0 => c.name,
        1 => c.breed,
        _ => c.body.name(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn label_ptr(i: usize, field: u8) -> *const u8 {
    label(i, field).as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn label_len(i: usize, field: u8) -> usize {
    label(i, field).len()
}

// The desktop picker fits each rig separately. Here all twelve must stand
// on the same ground at the same scale, including the little chicks.
#[unsafe(no_mangle)]
pub extern "C" fn portrait(i: usize, time: f32, size: f32) -> *const u8 {
    static RIGS: LazyLock<Vec<Rig>> = LazyLock::new(|| chickens().iter().map(Rig::new).collect());
    let rig = &RIGS[i];
    let mut pose = if time < 0. {
        rig.rest_pose()
    } else {
        walk_in_place(rig, time * 2.)
    };
    pose.heading = if rig.chicken().body == Body::Rooster {
        2.7
    } else {
        0.4
    };
    if time >= 0. {
        pose.heading += time * std::f32::consts::FRAC_PI_2;
    }
    let view = rig.view_for_height(size * rig.height(), 1.);
    PORTRAIT.with_borrow_mut(|drawing| {
        *drawing = rig.draw(&pose, &view, Finish::LightKeyline);
        drawing.pixels.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn bounds(index: usize) -> i32 {
    PORTRAIT.with_borrow(|d| [d.origin[0], d.origin[1], d.width as i32, d.height as i32][index])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_pictures_keep_the_same_leader() {
        let slot = launch(1);
        let draw = |x| step(slot, 0.1, x, 370., 0, 0, 0., 900., 560., 0.12);
        draw(420.);
        let mother = leader(slot);
        for _ in 0..830 {
            draw(420.);
        }
        for i in 0..20 {
            draw(420. + i as f32 * 9.);
            assert_eq!(count(slot), 4);
            assert!((0..4).any(|n| id(slot, n) == mother));
            assert_eq!(leader(slot), mother);
        }
    }

    #[test]
    fn replaying_an_example_does_not_reset_the_yard_or_night() {
        let yard = launch(11);
        let example = launch(0);
        let night = launch(0);
        let draw = |slot, pressed| step(slot, 0.1, 230., 175., 0, pressed, 0., 360., 240., 0.1);
        draw(yard, 1);
        for _ in 0..330 {
            draw(night, 0);
        }
        assert_eq!(count(night), 2); // hen and egg
        draw(example, 1);
        restart(example);
        assert_eq!(count(example), 0);
        assert_eq!(action(example), u8::MAX);
        assert_eq!(take_cue(example), -1);
        assert_eq!(action(yard), Behaviour::Click as u8);
        assert_eq!(take_cue(yard) >> 32, Sound::Peck as i64);
        for _ in 0..75 {
            draw(night, 0);
        }
        assert_eq!(count(night), 3); // hen, chick and shell
        assert_eq!(action(night), Behaviour::Sleep as u8);
        choose(yard, 2, false);
        assert_eq!(action(yard), u8::MAX);
    }
}
