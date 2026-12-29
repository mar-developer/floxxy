#![cfg(not(target_arch = "wasm32"))]
use floxxy_core::{ffi::*, *};
use std::{ffi::CStr, mem::MaybeUninit, ptr, slice};

#[test]
fn catalog_step_picture_cue_and_preview_through_c() {
    // SAFETY: all buffers belong to this scope. Borrowed pixels are read
    // before the next mutable call, and the handle is freed exactly once.
    unsafe {
        assert_eq!(floxxy_sim_step(ptr::null_mut(), ptr::null()).next_in, 0.1);
        let mut count = 0;
        let entries = floxxy_sim_catalog(&mut count);
        assert_eq!(count, Sim::catalog().len());
        for (entry, rust) in slice::from_raw_parts(entries, count)
            .iter()
            .zip(Sim::catalog())
        {
            assert_eq!(entry.id, rust.id);
            assert_eq!(entry.body, rust.body);
            assert_eq!(CStr::from_ptr(entry.name).to_str().unwrap(), rust.name);
            assert_eq!(CStr::from_ptr(entry.breed).to_str().unwrap(), rust.breed);
        }
        let sim = floxxy_sim_new(FloxxyConfig {
            seed: 4,
            pixel_order: 0,
        });
        assert!(!sim.is_null());
        floxxy_sim_set_quick_rest(sim, true);
        assert_eq!(floxxy_sim_chicken(sim), ChickenId(0));
        floxxy_sim_set_chicken(sim, ChickenId(2));
        floxxy_sim_set_size(sim, Size::Small as u8);
        floxxy_sim_set_size(sim, 255);
        assert_eq!(floxxy_sim_size(sim), Size::Small);
        assert_eq!(floxxy_sim_chicken(sim), ChickenId(2));
        let screen = Screen {
            frame: Rect {
                x: 0.,
                y: 0.,
                w: 900.,
                h: 500.,
            },
            units_per_point: 1.,
            pixels_per_unit: 2.,
        };
        let mut input = FloxxyInput {
            dt: 0.016,
            pointer: Point { x: 200., y: 230. },
            held: Buttons(0),
            pressed: Buttons(1),
            scroll: 0.,
            screens: &screen,
            screen_count: 1,
        };
        assert!(floxxy_sim_step(sim, &input).next_in > 0.);
        assert_eq!(floxxy_sim_picture_count(sim), 1);
        let mut picture = MaybeUninit::uninit();
        assert!(!floxxy_sim_picture(sim, 1, picture.as_mut_ptr()));
        assert!(floxxy_sim_picture(sim, 0, picture.as_mut_ptr()));
        let picture = picture.assume_init();
        assert_eq!(picture.width_px as f32, picture.w * 2.);
        assert!(picture.changed);
        let pixels = slice::from_raw_parts(
            picture.pixels,
            (picture.width_px * picture.height_px * 4) as usize,
        );
        assert!(pixels.iter().any(|&byte| byte != 0));
        let mut cue = MaybeUninit::uninit();
        assert!(!floxxy_sim_take_cue(sim, ptr::null_mut()));
        assert!(floxxy_sim_take_cue(sim, cue.as_mut_ptr()));
        assert_eq!(cue.assume_init().sound, Sound::Peck);
        assert!(!floxxy_sim_take_cue(sim, cue.as_mut_ptr()));
        floxxy_sim_set_paused(sim, true);
        assert!(floxxy_sim_paused(sim));
        assert_eq!(floxxy_sim_picture_count(sim), 0);
        floxxy_sim_set_paused(sim, false);
        input.screens = ptr::null();
        assert_eq!(floxxy_sim_step(sim, &input), Step::default());
        input.screen_count = 0;
        assert!(floxxy_sim_step(sim, &input).next_in > 0.);
        floxxy_sim_free(sim);
        floxxy_sim_free(ptr::null_mut());
        assert_eq!(floxxy_sim_picture_count(ptr::null()), 0);

        let mut pixels = vec![0; 64 * 64 * 4];
        assert!(!floxxy_preview(
            ChickenId(2),
            1.,
            64,
            1,
            pixels.as_mut_ptr(),
            pixels.len() - 1
        ));
        assert!(floxxy_preview(
            ChickenId(2),
            1.,
            64,
            1,
            pixels.as_mut_ptr(),
            pixels.len()
        ));
        assert_eq!(pixels, preview(ChickenId(2), 1., 64, PixelOrder::Bgra));
    }
}
