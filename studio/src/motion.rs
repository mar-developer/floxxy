//! Review and time the actual desktop simulation. No poses are authored here.
use crate::canvas::{Canvas, Colour, DARK, LIGHT, Result, save_gif};
use floxxy_core::{Behaviour::*, *};
use std::{path::Path, time::Instant};

const W: usize = 400;
const H: usize = 432;
const CELL: usize = 360;
const FEET: i32 = 320;
const DT: f32 = 0.04;
const SCALE: f32 = 2.;

fn screen(density: f32) -> Screen {
    Screen {
        frame: Rect {
            x: -50000.,
            y: -50000.,
            w: 100000.,
            h: 100000.,
        },
        units_per_point: 1.,
        pixels_per_unit: density,
    }
}

struct Stage {
    sim: Sim,
    x: f32,
    y: f32,
    out: Vec<(String, Vec<Canvas>, usize)>,
    background: Colour,
}

impl Stage {
    fn frame(&mut self, dt: f32, pressed: bool, held: bool, scroll: f32) {
        self.sim.step(&Input {
            pointer: Point {
                x: self.x,
                y: self.y,
            },
            dt,
            pressed: Buttons(pressed.into()),
            held: Buttons(held.into()),
            scroll,
            screens: &[screen(SCALE)],
        });
        while self.sim.take_cue().is_some() {}
    }

    fn bird(&self) -> Animation {
        *self.sim.animations().next().unwrap()
    }

    fn photo(&self, mark: bool) -> Canvas {
        self.view(mark, W, H, W as i32 / 2, FEET)
    }

    fn view(&self, mark: bool, width: usize, height: usize, anchor: i32, feet: i32) -> Canvas {
        let mut c = Canvas::new(width, height, self.background).expect("fixed review frame");
        let a = self.bird();
        let map = |x: f32, y: f32| {
            (
                anchor + ((x - a.position.x) * SCALE).round() as i32,
                feet + ((y - a.position.y) * SCALE).round() as i32,
            )
        };
        for i in 0..self.sim.picture_count() {
            let p = self.sim.picture(i);
            let (x, y) = map(p.x, p.y);
            c.lay(
                &Drawing {
                    width: p.width_px as usize,
                    height: p.height_px as usize,
                    origin: [0, 0],
                    pixels: p.pixels.to_vec(),
                },
                x,
                y,
            );
        }
        if mark {
            let (x, y) = map(self.x, self.y);
            if x > 6 && y > 6 && x < width as i32 - 6 && y < height as i32 - 6 {
                // A little crosshair with a clear centre at the pointer tip.
                let ink = if self.background == LIGHT {
                    DARK
                } else {
                    LIGHT
                };
                for d in [-6, 3] {
                    c.fill((x + d) as usize, y as usize, 4, 1, ink);
                    c.fill(x as usize, (y + d) as usize, 1, 4, ink);
                }
            }
        }
        c
    }

    fn clip(
        &mut self,
        name: &str,
        n: usize,
        still: usize,
        mut update: impl FnMut(&mut Stage, usize),
    ) {
        let frames = (0..n)
            .map(|i| {
                update(self, i);
                self.photo(matches!(
                    name,
                    "peck" | "click" | "double-click" | "drag" | "watch"
                ))
            })
            .collect();
        self.out.push((name.into(), frames, still));
    }

    fn wait(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(0.1, false, false, 0.);
        }
    }

    fn until(&mut self, action: Behaviour) {
        // Idle time starts on arrival, which varies with the body and distance.
        for _ in 0..300 {
            if self.bird().behaviour == action {
                return;
            }
            self.wait(1);
        }
        panic!("did not reach {action:?}");
    }

    fn still(&mut self, name: &str, n: usize, still: usize) {
        self.clip(name, n, still, |s, _| s.frame(DT, false, false, 0.));
    }

    fn script(&mut self, body: Body) {
        self.frame(0., false, false, 0.);
        self.still("watch", 13, 6);
        self.still("peck", 16, 4);
        self.clip("click", 13, 3, |s, i| s.frame(DT, i == 1, false, 0.));
        for (name, direction) in [("scratch", 1.), ("reverse", -1.)] {
            self.clip(name, 14, 3, |s, i| {
                s.frame(DT, false, false, if i == 0 { direction } else { 0. })
            });
        }
        self.clip("drag", 28, 7, |s, i| {
            s.x += 2.;
            s.frame(DT, i == 0, i < 23, 0.);
        });
        self.clip("startle", 44, 9, |s, i| s.frame(DT, i < 4, false, 0.));
        self.clip("walk", 28, 12, |s, _| {
            s.x = s.bird().position.x + 92.;
            s.frame(DT, false, false, 0.);
        });
        self.clip("turn", 24, 4, |s, i| {
            s.x = s.bird().position.x + if i < 12 { -94. } else { 94. };
            s.frame(DT, false, false, 0.);
        });
        self.clip("run", 26, 13, |s, _| {
            s.x = s.bird().position.x + 255.;
            s.frame(DT, false, false, 0.);
        });
        if body == Body::Chick {
            for _ in 0..120 {
                self.x = self.bird().position.x + 255.;
                self.frame(DT, false, false, 0.);
                if self.bird().behaviour == Stumble {
                    break;
                }
            }
            assert_eq!(self.bird().behaviour, Stumble);
            self.clip("stumble", 19, 2, |s, _| {
                s.x = s.bird().position.x + 255.;
                s.frame(DT, false, false, 0.);
            });
        }
        self.clip("takeoff", 12, 3, |s, i| {
            if i == 2 {
                s.x += 1380.;
                s.y += 1100.;
            }
            s.frame(DT, false, false, 0.);
        });
        self.still("fly", 20, 10);
        while self.x - self.bird().position.x > 305. {
            self.frame(DT, false, false, 0.);
        }
        self.still("descent", 7, 5);
        self.still("land", 14, 2);
        // Give the rest sequence a known start regardless of how far
        // this bird flew. Let every loop include its own wind-up.
        self.x = self.bird().position.x + 90.;
        self.y = self.bird().position.y;
        self.frame(DT, false, false, 0.);
        self.until(Look);
        self.still("look", 60, 43);
        self.until(Forage);
        self.still("forage", 30, 13);
        self.wait(63);
        self.still("settle", 90, 46);
        assert_eq!(self.bird().behaviour, Sleep);
        self.still("sleep", 90, 34);
        if body == Body::Hen {
            self.wait(65);
            assert_eq!(self.sim.picture_count(), 1);
            self.still("egg", 123, 19);
        }
        self.clip("wake", 24, 5, |s, i| {
            if i == 3 {
                s.x += 12.;
            }
            s.frame(DT, false, false, 0.);
        });
        if body == Body::Rooster {
            let (_, frames, _) = self.out.last().unwrap();
            self.out.push(("crow".into(), frames[2..].to_vec(), 11));
        }
    }
}

pub fn review(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut sheet = Canvas::new(W * 6, (CELL + 32) * 10, LIGHT)?;
    for (row, info) in Sim::catalog()
        .iter()
        .take_while(|c| c.breed == Sim::catalog()[0].breed)
        .enumerate()
    {
        for bg in [LIGHT, DARK] {
            if bg == DARK && info.body != Body::Rooster {
                continue;
            }
            let mut stage = Stage {
                sim: Sim::new(Config::default()),
                x: 0.,
                y: 0.,
                out: vec![],
                background: bg,
            };
            stage.sim.set_chicken(info.id);
            stage.sim.set_quick_rest(true);
            stage.script(info.body);
            assert_eq!(stage.out.len(), 20);
            // Line up each body's own action in the last column.
            let special = stage
                .out
                .iter()
                .position(|(name, ..)| matches!(name.as_str(), "egg" | "stumble" | "crow"))
                .unwrap();
            let unique = stage.out.remove(special);
            stage.out.push(unique);
            for (index, (name, frames, still)) in stage.out.iter().enumerate() {
                let suffix = if bg == LIGHT { "light" } else { "dark" };
                let path = dir.join(format!("{}-{name}-{suffix}.gif", info.name.to_lowercase()));
                save_gif(frames, 4, &path)?;
                if bg == LIGHT {
                    let left = (index % 2 + row * 2) * W;
                    let top = index / 2 * (CELL + 32);
                    sheet.paste_centred(&frames[*still], left, top, CELL);
                    label(
                        &mut sheet,
                        &format!("{}   {name}", info.name),
                        left,
                        top + CELL,
                    );
                }
            }
            println!("Saved {} {} loops", stage.out.len(), info.name);
        }
    }
    sheet.save_png(&dir.join("contact-sheet.png"))
}

// Original five by seven block capitals for the contact sheet.
fn label(c: &mut Canvas, text: &str, x: usize, y: usize) {
    const LETTERS: [[u8; 7]; 26] = [
        [14, 17, 17, 31, 17, 17, 17],
        [30, 17, 17, 30, 17, 17, 30],
        [15, 16, 16, 16, 16, 16, 15],
        [30, 17, 17, 17, 17, 17, 30],
        [31, 16, 16, 30, 16, 16, 31],
        [31, 16, 16, 30, 16, 16, 16],
        [15, 16, 16, 19, 17, 17, 15],
        [17, 17, 17, 31, 17, 17, 17],
        [14, 4, 4, 4, 4, 4, 14],
        [7, 2, 2, 2, 2, 18, 12],
        [17, 18, 20, 24, 20, 18, 17],
        [16, 16, 16, 16, 16, 16, 31],
        [17, 27, 21, 21, 17, 17, 17],
        [17, 25, 25, 21, 19, 19, 17],
        [14, 17, 17, 17, 17, 17, 14],
        [30, 17, 17, 30, 16, 16, 16],
        [14, 17, 17, 17, 21, 18, 13],
        [30, 17, 17, 30, 20, 18, 17],
        [15, 16, 16, 14, 1, 1, 30],
        [31, 4, 4, 4, 4, 4, 4],
        [17, 17, 17, 17, 17, 17, 14],
        [17, 17, 17, 17, 17, 10, 4],
        [17, 17, 17, 21, 21, 21, 10],
        [17, 17, 10, 4, 10, 17, 17],
        [17, 17, 10, 4, 4, 4, 4],
        [31, 1, 2, 4, 8, 16, 31],
    ];
    let start = x + (W - text.len() * 14) / 2;
    for (i, b) in text.to_ascii_uppercase().bytes().enumerate() {
        if b == b' ' {
            continue;
        }
        for (row, bits) in LETTERS[(b - b'A') as usize].iter().enumerate() {
            for col in 0..5 {
                if bits & (16 >> col) != 0 {
                    c.fill(start + i * 14 + col * 2, y + row * 2, 2, 2, DARK);
                }
            }
        }
    }
}

/// Record only the actions that changed in the joined simulation.
pub fn joined(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    for info in Sim::catalog() {
        let stem = info.name.to_lowercase();
        let mut preview_frames = Vec::new();
        for i in 0..100 {
            let mut c = Canvas::new(156, 156, LIGHT)?;
            let pixels = preview(info.id, i as f32 * DT, 156, PixelOrder::Rgba);
            c.lay(
                &Drawing {
                    pixels,
                    width: 156,
                    height: 156,
                    origin: [0, 0],
                },
                0,
                0,
            );
            preview_frames.push(c);
        }
        save_gif(&preview_frames, 4, &dir.join(format!("{stem}-picker.gif")))?;
        let mut stage = Stage {
            sim: Sim::new(Config::default()),
            x: 0.,
            y: 0.,
            out: vec![],
            background: LIGHT,
        };
        stage.sim.set_chicken(info.id);
        stage.sim.set_quick_rest(true);
        stage.frame(0., false, false, 0.);
        if info.breed == Sim::catalog()[0].breed {
            stage.clip("double-click", 20, 0, |s, i| {
                s.frame(DT, i == 3 || i == 6, false, 0.)
            });
            stage.clip("takeoff", 36, 0, |s, i| {
                if i == 4 {
                    s.x -= 1800.;
                }
                s.frame(DT, false, false, 0.);
            });
            stage.x = stage.bird().position.x;
            stage.y += 240.;
            stage.frame(DT, false, false, 0.);
            stage.until(Sleep);
            if info.body == Body::Hen {
                stage.wait(104);
                assert_eq!(stage.sim.picture_count(), 1);
                stage.still("egg", 122, 0);
                assert_eq!(stage.sim.picture_count(), 2);
            }
            stage.clip("wake", 36, 0, |s, i| {
                if i == 4 {
                    s.x += 850.;
                }
                s.frame(DT, false, false, 0.);
            });
        } else if matches!(info.breed, "White Leghorn" | "Silkie") {
            stage.still("peck", 27, 0);
            stage.clip("walk", 42, 0, |s, _| {
                s.x = s.bird().position.x + 95.;
                s.frame(DT, false, false, 0.);
            });
        }
        for (name, frames, _) in &stage.out {
            save_gif(frames, 4, &dir.join(format!("{stem}-{name}.gif")))?;
        }
        println!(
            "{} • GIFs including picker {}",
            info.name,
            1 + stage.out.len()
        );
    }
    Ok(())
}

/// Keep the camera on the hen. Both birds, egg and shell are live pictures.
pub fn hatchling(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    for info in Sim::catalog()
        .iter()
        .filter(|info| matches!(info.name, "Ruby" | "Mochi"))
    {
        let mut stage = Stage {
            sim: Sim::new(Config::default()),
            x: 0.,
            y: 0.,
            out: vec![],
            background: LIGHT,
        };
        stage.sim.set_chicken(info.id);
        stage.sim.set_quick_rest(true);
        stage.wait(365);
        for (name, n, speed) in [
            ("hatch", 175, 0.),
            ("walk", 84, 87.),
            ("run", 85, 230.),
            ("settle", 104, 0.),
        ] {
            if name == "settle" {
                stage.until(Forage);
                stage.wait(74);
            }
            let mut frames = Vec::new();
            for _ in 0..n {
                stage.x += DT * speed;
                stage.frame(DT, false, false, 0.);
                frames.push(stage.view(false, 576, 300, 390, 205));
            }
            let file = dir.join(format!("{}-{name}.gif", info.name.to_lowercase()));
            save_gif(&frames, 4, &file)?;
            println!("{}", file.display());
        }
    }
    Ok(())
}

pub fn time() -> Result<()> {
    println!("name size action steps changed median_ms slowest_ms busy_percent");
    for info in Sim::catalog() {
        for size in [Size::Medium, Size::Large] {
            for action in [Walk, Fly, Watch, Look, Sleep] {
                let mut sim = Sim::new(Config::default());
                sim.set_chicken(info.id);
                sim.set_quick_rest(true);
                sim.set_size(size);
                let mut input = Input {
                    dt: 0.,
                    screens: &[screen(2.)],
                    ..Input::default()
                };
                sim.step(&input);
                input.dt = 0.1;
                for _ in 0..match action {
                    Look => 51,
                    Sleep => 214,
                    _ => 0,
                } {
                    sim.step(&input);
                }
                let mut times = Vec::new();
                let mut changed = 0;
                let mut seconds = 0.;
                input.dt = match action {
                    Watch => 1. / 30.,
                    Look => 0.05,
                    Sleep => 0.1,
                    _ => 1. / 60.,
                };
                let count = match action {
                    Watch => 15,
                    Look => 72,
                    Sleep => 72,
                    _ => 96,
                };
                for i in 0..count {
                    if matches!(action, Walk | Fly) {
                        let a = sim.animations().next().unwrap().position;
                        let t = (i % 24) as f32 / 12. - 1.;
                        let (x, y) = match i / 24 {
                            0 => (1., t),
                            1 => (-t, 1.),
                            2 => (-1., -t),
                            _ => (t, -1.),
                        };
                        let gap = if action == Walk { 96. } else { 850. };
                        input.pointer = Point {
                            x: a.x + gap * x,
                            y: a.y + gap * y,
                        };
                    }
                    let start = Instant::now();
                    sim.step(&input);
                    std::hint::black_box(sim.picture(0));
                    times.push(start.elapsed().as_secs_f64() * 1000.);
                    assert_eq!(sim.animations().next().unwrap().behaviour, action);
                    changed += usize::from(sim.picture(0).changed);
                    seconds += input.dt;
                    while sim.take_cue().is_some() {}
                }
                times.sort_by(f64::total_cmp);
                let n = times.len();
                let median = (times[(n - 1) / 2] + times[n / 2]) * 0.5;
                let busy = times.iter().sum::<f64>() / (10. * f64::from(seconds));
                println!(
                    "{} {size:?} {action:?} {n} {changed} {median:.3} {:.3} {busy:.2}",
                    info.name,
                    times[n - 1]
                );
            }
        }
    }
    Ok(())
}
