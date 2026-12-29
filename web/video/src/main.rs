//! Films the chickens for the explainer. The real core, stepped 60 times a
//! second with the apps' own daily rest timings, plays one shot for each line
//! of the narration. The shots take their lengths from the narration, so a new
//! voice re-times them. Long waits are stepped in full and left out.
mod studio;

use std::{env, fs, path::PathBuf};
use studio::{Shot, Studio};

const RUBY: u16 = 0;
const RUSTY: u16 = 1;
const PEARL: u16 = 3;
const DOT: u16 = 5;
const ONYX: u16 = 7;
const MOCHI: u16 = 9;

/// The terminal's icon in the Dock.
const TERMINAL: (f32, f32) = (480., 668.);

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn main() {
    let mut args = env::args_os().skip(1).map(PathBuf::from);
    let (Some(plan), Some(out)) = (args.next(), args.next()) else {
        panic!("give the shot list and a folder for the pictures");
    };
    // Each line: the shot's frames, then the start and end of each sentence.
    let shots: Vec<Shot> = fs::read_to_string(plan)
        .expect("the shot list can be read")
        .lines()
        .map(|line| {
            let mut words = line.split_whitespace();
            let frames = words.next().unwrap().parse().unwrap();
            let times: Vec<f32> = words.map(|w| w.parse().unwrap()).collect();
            Shot {
                frames,
                parts: times
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|p| (p[0], p[1]))
                    .collect(),
            }
        })
        .collect();
    let [hello, chase, flock, rest, egg, family, click, both, card] = &shots[..] else {
        panic!("the shot list has {} shots, not 9", shots.len());
    };
    let mut s = Studio::new(out);

    // 1. She walks in from the display next door, after the pointer: over the
    // sea, the terminal and the rocks.
    s.beside = true;
    s.unseen(2.1, &[(0., -420., 590.), (2.1, 60., 590.)]);
    s.begin();
    let end = hello.end();
    s.go(
        end,
        &[
            (end * 0.25, 330., 585.),
            (end * 0.5, 590., 600.),
            (end * 0.75, 850., 580.),
            (end, 1130., 590.),
        ],
    );
    s.beside = false;

    // 2. A run along the bottom of the screen, then a flick of the pointer to
    // the far corner and a flight.
    s.begin();
    let fast = chase.parts[1].0;
    let end = chase.end();
    s.go(fast, &[(fast * 0.5, 700., 600.), (fast - 0.1, 170., 585.)]);
    let down = fast + 1.35;
    s.go(down, &[(fast + 0.3, 1160., 325.)]);
    s.go(end, &[(end, 1000., 320.)]);

    // 3. Six of the twelve, from all four breeds.
    s.begin();
    let end = flock.end();
    let birds = [RUSTY, PEARL, DOT, ONYX, MOCHI, RUBY];
    let each = end / birds.len() as f32;
    // Over the picture in the page, where pale feathers show.
    let path = [
        (1000., 320.),
        (1120., 335.),
        (1030., 350.),
        (890., 340.),
        (970., 320.),
        (1100., 335.),
        (920., 345.),
    ];
    for (i, bird) in birds.into_iter().enumerate() {
        s.pick(bird, true);
        // The whole path each time, so the hand never stops for a change.
        let keys: Vec<_> = (0..path.len())
            .map(|k| (each * k as f32, path[k].0, path[k].1))
            .collect();
        s.follow(each * (i + 1) as f32, &keys);
    }

    // 4. A hen settles. A rooster sleeps, and crows when the pointer moves.
    s.begin();
    let (stop, doze) = (rest.parts[0], rest.parts[1]);
    s.go(stop.0 + 0.45, &[(0.3, 950., 322.)]);
    // She has begun to lower herself.
    s.skip_to(41.9);
    s.stay(doze.0 - 0.1);
    s.pick(ONYX, false);
    s.skip_to(51.4);
    // The crow comes after the word.
    let call = doze.1 + 0.1;
    s.stay(call);
    let end = rest.end();
    s.wake(
        end,
        &[
            (call + 0.3, 1020., 312.),
            (call + 0.9, 1030., 314.),
            (end + 0.2, 930., 322.),
        ],
    );

    // 5. An egg after a minute, a chick a minute later.
    s.begin();
    let (lay, hatch) = (egg.parts[0], egg.parts[1]);
    s.pick(RUBY, false);
    s.go(mix(lay.0, lay.1, 0.3), &[(0.4, 950., 322.)]);
    // The egg comes after the first sentence, and the chick after the second.
    let ready = f64::from(lay.1 + 0.03 - s.now());
    s.skip_to(60.03 - ready);
    s.stay(hatch.0 - 0.1);
    let ready = f64::from(hatch.1 + 0.1 - s.now());
    s.skip_to(120.03 - ready);
    s.stay(egg.end());

    // 6. Three chicks, the most a hen can have. They follow her from the page
    // round to the rocks and along the whole screen. She is already running at
    // the cut.
    s.begin();
    s.skip_to(362.);
    s.unseen(0.9, &[(0., 950., 322.), (0.9, 1140., 360.)]);
    let end = family.end();
    s.go(
        end,
        &[
            (end * 0.18, 1245., 470.),
            (end * 0.36, 1130., 600.),
            (end * 0.68, 620., 605.),
            (end, 170., 600.),
        ],
    );

    // 7. She stands on the Dock. The pointer goes through her and presses the
    // icon under her, so the terminal comes to the front. Then it brings the
    // page back.
    s.begin();
    let said = click.parts[0];
    let first = mix(said.0, said.1, 0.62);
    let second = said.1 + 0.05;
    s.go(
        first - 0.3,
        &[(first * 0.3, 300., 660.), (first * 0.66, 548., 700.)],
    );
    s.go(first, &[(first - 0.06, TERMINAL.0, TERMINAL.1)]);
    s.click();
    s.go(
        second,
        &[
            (first + 0.45, TERMINAL.0, TERMINAL.1),
            (second - 0.12, 1010., 340.),
        ],
    );
    s.click();
    s.stay(click.end());

    // 8. The same birds on the other desktop.
    s.begin();
    let end = both.end();
    s.go(
        end,
        &[
            (0.3, 1010., 340.),
            (end * 0.55, 1130., 590.),
            (end, 760., 600.),
        ],
    );

    // 9. The end card.
    s.begin();
    let end = card.end();
    s.beside = true;
    s.unseen(3., &[(0., -500., 605.), (3., 40., 605.)]);
    s.go(end, &[(end * 0.45, 850., 605.), (end * 0.6, 850., 605.)]);
    s.finish();
}
