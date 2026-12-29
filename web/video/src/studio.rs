//! Steps the core as the apps do and keeps what it draws: one see-through
//! picture per frame, the pointer's place, and every cue with its frame.
use floxxy_core::{
    Behaviour, Buttons, ChickenId, Config, Cue, Input, PixelOrder, Point, Rect, Screen, Sim, Size,
    Sound,
};
use std::{fmt::Write as _, fs, io::BufWriter, path::PathBuf};

pub const RATE: u32 = 60;
pub const DT: f32 = 1. / RATE as f32;
/// The desktop in points: a small laptop. The film shows a point as 1.5 pixels.
pub const WIDE: f32 = 1280.;
pub const HIGH: f32 = 720.;
/// Pixels drawn for each point: the film's own, so nothing is resized.
const DENSITY: f32 = 1.5;
/// Keep this much beyond the desktop's edges, in points.
const MARGIN: f32 = 40.;
/// Frames to blend two takes at a cut. More, and a bird looks like a ghost.
const BLEND: u32 = 3;
/// In the order of the core's Sound.
const CLIPS: [&str; 8] = [
    "cluck", "peck", "squawk", "flap", "crow", "cheep", "coo", "egg-pop",
];

/// A pointer place at a time, in seconds from the start of the shot.
pub type Key = (f32, f32, f32);

/// A smooth hand movement through the keys, still before and after them.
fn glide(keys: &[Key], t: f32) -> Point {
    let last = keys.len() - 1;
    let point = |i: usize| Point {
        x: keys[i].1,
        y: keys[i].2,
    };
    if t <= keys[0].0 {
        return point(0);
    }
    let Some(i) = (0..last).find(|&i| t < keys[i + 1].0) else {
        return point(last);
    };
    let slope = |i: usize| {
        // The ends, and two equal places in a row, are stops.
        if i == 0 || i == last || point(i) == point(i - 1) || point(i) == point(i + 1) {
            return Point::default();
        }
        let (a, b) = (keys[i - 1], keys[i + 1]);
        Point {
            x: (b.1 - a.1) / (b.0 - a.0),
            y: (b.2 - a.2) / (b.0 - a.0),
        }
    };
    let span = keys[i + 1].0 - keys[i].0;
    let u = (t - keys[i].0) / span;
    let (a, b, from, to) = (point(i), point(i + 1), slope(i), slope(i + 1));
    let curve = |a: f32, b: f32, from: f32, to: f32| {
        let (u2, u3) = (u * u, u * u * u);
        a * (2. * u3 - 3. * u2 + 1.)
            + b * (3. * u2 - 2. * u3)
            + span * (from * (u3 - 2. * u2 + u) + to * (u3 - u2))
    };
    Point {
        x: curve(a.x, b.x, from.x, to.x),
        y: curve(a.y, b.y, from.y, to.y),
    }
}

/// One line of the narration, in seconds from the start of its shot.
pub struct Shot {
    pub frames: u32,
    /// Start and end of each spoken sentence.
    pub parts: Vec<(f32, f32)>,
}

impl Shot {
    pub fn end(&self) -> f32 {
        self.frames as f32 * DT
    }
}

pub struct Studio {
    pub sim: Sim,
    pub pointer: Point,
    /// A second display to the left, for walking in from it.
    pub beside: bool,
    /// Seconds the picked bird has stood still under a still pointer.
    rest: f64,
    was: Option<Behaviour>,
    birds: usize,
    /// Frame in the video, and the frame its shot began.
    frame: u32,
    began: u32,
    press: bool,
    held: u32,
    fresh: bool,
    /// The picture before a cut, and how many frames it has left.
    old: Option<(usize, u32)>,
    pictures: usize,
    last: Vec<(u32, f32, f32)>,
    out: PathBuf,
    frames: Vec<String>,
    boxes: Vec<String>,
    cues: Vec<String>,
    joins: Vec<String>,
    names: Vec<String>,
    clicks: Vec<String>,
}

impl Studio {
    pub fn new(out: PathBuf) -> Self {
        fs::create_dir_all(&out).expect("the folder can be made");
        let mut sim = Sim::new(Config {
            seed: 12,
            pixel_order: PixelOrder::Rgba,
        });
        sim.set_size(Size::Large);
        Self {
            sim,
            pointer: Point::default(),
            beside: false,
            rest: 0.,
            was: None,
            birds: 0,
            frame: 0,
            began: 0,
            press: false,
            held: 0,
            fresh: true,
            old: None,
            pictures: 0,
            last: Vec::new(),
            out,
            frames: Vec::new(),
            boxes: Vec::new(),
            cues: Vec::new(),
            joins: Vec::new(),
            names: Vec::new(),
            clicks: Vec::new(),
        }
    }

    pub fn begin(&mut self) {
        self.began = self.frame;
    }

    /// Seconds since the shot began.
    pub fn now(&self) -> f32 {
        (self.frame - self.began) as f32 * DT
    }

    pub fn pick(&mut self, id: u16, named: bool) {
        self.sim.set_chicken(ChickenId(id));
        self.rest = 0.;
        self.fresh = true;
        if self.pictures > 0 {
            self.old = Some((self.pictures - 1, BLEND));
        }
        let bird = Sim::catalog()[usize::from(id)];
        let body = format!("{:?}", bird.body).to_lowercase();
        if named {
            self.names.push(format!(
                r#"{{"at":{},"name":"{}","breed":"{} {body}"}}"#,
                self.frame, bird.name, bird.breed
            ));
        }
    }

    /// One step without filming it.
    fn step(&mut self, pointer: Point) {
        let moved = pointer != self.pointer;
        self.pointer = pointer;
        let screen = |x: f32| Screen {
            frame: Rect {
                x,
                y: 0.,
                w: WIDE,
                h: HIGH,
            },
            units_per_point: 1.,
            pixels_per_unit: DENSITY,
        };
        let screens = [screen(0.), screen(-WIDE)];
        self.sim.step(&Input {
            dt: DT,
            pointer,
            held: Buttons(u8::from(self.held > 0)),
            pressed: Buttons(u8::from(self.press)),
            scroll: 0.,
            screens: &screens[..1 + usize::from(self.beside)],
        });
        let clicked = self.press || self.held > 0;
        self.press = false;
        self.held = self.held.saturating_sub(1);
        let birds = self.sim.animations().len();
        let now = self.sim.animations().next().map(|a| a.behaviour);
        use Behaviour::{Fly, Land, Run, Stumble, Walk};
        if moved || clicked || matches!(now, Some(Walk | Run | Fly | Land | Stumble)) {
            self.rest = 0.;
        } else {
            self.rest += f64::from(DT);
        }
        if birds > self.birds.max(1) {
            self.check("A hatch", 120. * (birds - 1) as f64);
        } else if now != self.was {
            match now {
                Some(Behaviour::Settle) => self.check("Settling", 40.),
                Some(Behaviour::Sleep) => self.check("Sleep", 50.),
                _ => {}
            }
        }
        self.was = now;
        self.birds = birds;
    }

    /// The narration says "a minute", so stop if the core ever disagrees.
    fn check(&self, what: &str, expected: f64) {
        println!(
            "{:6.2} s: {what} after {:.2} s of rest",
            self.clock(),
            self.rest
        );
        assert!((self.rest - expected).abs() < 0.1, "expected {expected} s");
    }

    fn clock(&self) -> f64 {
        f64::from(self.frame) / f64::from(RATE)
    }

    fn cue(&mut self) -> Option<Cue> {
        let cue = self.sim.take_cue()?;
        if cue.sound == Sound::EggPop {
            self.check("An egg", 60. + 120. * (self.birds - 1) as f64);
        }
        Some(cue)
    }

    fn film(&mut self, until: f32, keys: &[Key]) {
        assert!(
            keys.windows(2).all(|k| k[0].0 < k[1].0),
            "the pointer cannot go back in time: {keys:?}"
        );
        let end = self.began + (until * RATE as f32).round() as u32;
        while self.frame < end {
            self.step(glide(keys, self.now() + DT));
            while let Some(cue) = self.cue() {
                let clip = CLIPS[cue.sound as usize];
                println!("{:6.2} s: plays {clip} at {:.2}", self.clock(), cue.gain);
                self.cues.push(format!(
                    r#"{{"at":{},"clip":"{clip}","gain":{:.3}}}"#,
                    self.frame, cue.gain
                ));
            }
            self.keep();
        }
    }

    /// Film until `until`, moving from here through the keys.
    pub fn go(&mut self, until: f32, keys: &[Key]) {
        let mut path = vec![(self.now(), self.pointer.x, self.pointer.y)];
        path.extend(keys);
        self.film(until, &path);
    }

    /// Film along keys that began before this take.
    pub fn follow(&mut self, until: f32, keys: &[Key]) {
        self.film(until, keys);
    }

    /// Like `go`, but the hand is already moving at the first step. A sleeping
    /// bird only calls when the pointer leaves its spot at a normal pace.
    pub fn wake(&mut self, until: f32, keys: &[Key]) {
        let (now, from) = (self.now(), self.pointer);
        let (t, x, y) = keys[0];
        let back = 0.2 / (t - now);
        let mut path = vec![
            (
                now - 0.2,
                from.x - back * (x - from.x),
                from.y - back * (y - from.y),
            ),
            (now, from.x, from.y),
        ];
        path.extend(keys);
        self.film(until, &path);
    }

    /// Film with the pointer still.
    pub fn stay(&mut self, until: f32) {
        self.film(until, &[(0., self.pointer.x, self.pointer.y)]);
    }

    pub fn click(&mut self) {
        self.press = true;
        self.held = 6;
        self.clicks.push(format!(
            r#"{{"at":{},"x":{:.2},"y":{:.2}}}"#,
            self.frame, self.pointer.x, self.pointer.y
        ));
    }

    /// Step along the keys without filming.
    pub fn unseen(&mut self, seconds: f32, keys: &[Key]) {
        for i in 0..(seconds * RATE as f32) as u32 {
            self.step(glide(keys, (i + 1) as f32 * DT));
            while self.cue().is_some() {}
        }
        self.fresh = true;
    }

    /// Step through a wait without filming it, up to this much rest. The picture dissolves across the cut.
    pub fn skip_to(&mut self, rest: f64) {
        assert!(self.rest < rest, "already rested for {} s", self.rest);
        while self.rest < rest {
            self.step(self.pointer);
            while self.cue().is_some() {}
        }
        self.fresh = true;
        if self.pictures > 0 && self.frame > self.began {
            self.old = Some((self.pictures - 1, BLEND));
        }
    }

    /// Keep this frame: its birds in one picture, and where everything is.
    fn keep(&mut self) {
        if self.fresh {
            self.joins.push(self.frame.to_string());
        }
        let now: Vec<_> = (0..self.sim.picture_count())
            .map(|i| {
                let p = self.sim.picture(i);
                (p.id, p.x, p.y)
            })
            .collect();
        let changed = (0..now.len()).any(|i| self.sim.picture(i).changed);
        if self.fresh || changed || now != self.last {
            self.save();
            self.last = now;
            self.fresh = false;
        }
        let bird = self
            .sim
            .animations()
            .next()
            .expect("a bird after every step");
        let mut line = format!(
            "[{},{:.2},{:.2},{:.1},{:.1}",
            self.pictures - 1,
            self.pointer.x,
            self.pointer.y,
            bird.position.x,
            bird.position.y
        );
        if let Some((old, left)) = self.old {
            let _ = write!(line, ",{old},{:.3}", left as f32 / (BLEND + 1) as f32);
            self.old = (left > 1).then_some((old, left - 1));
        }
        line.push(']');
        self.frames.push(line);
        self.frame += 1;
    }

    fn save(&mut self) {
        let place = |v: f32| (v * DENSITY).round() as i32;
        let edge = [
            place(-MARGIN),
            place(-MARGIN),
            place(WIDE + MARGIN),
            place(HIGH + MARGIN),
        ];
        // The smallest box around every picture, cut at the desktop's edges.
        let mut area = [edge[2], edge[3], edge[0], edge[1]];
        for i in 0..self.sim.picture_count() {
            let p = self.sim.picture(i);
            let (x, y) = (place(p.x), place(p.y));
            assert_eq!(p.width_px as i32, place(p.w), "one pixel to a pixel");
            area[0] = area[0].min(x).max(edge[0]);
            area[1] = area[1].min(y).max(edge[1]);
            area[2] = area[2].max(x + p.width_px as i32).min(edge[2]);
            area[3] = area[3].max(y + p.height_px as i32).min(edge[3]);
        }
        let [left, top, ..] = area;
        let wide = (area[2] - left).max(1) as usize;
        let high = (area[3] - top).max(1) as usize;
        let mut pixels = vec![0u8; 4 * wide * high];
        for i in 0..self.sim.picture_count() {
            let p = self.sim.picture(i);
            let (x, y) = (place(p.x) - left, place(p.y) - top);
            for (row, line) in p.pixels.chunks_exact(4 * p.width_px as usize).enumerate() {
                let to_y = y + row as i32;
                if !(0..high as i32).contains(&to_y) {
                    continue;
                }
                for (column, over) in line.as_chunks::<4>().0.iter().enumerate() {
                    let to_x = x + column as i32;
                    if over[3] == 0 || !(0..wide as i32).contains(&to_x) {
                        continue;
                    }
                    let at = 4 * (to_y as usize * wide + to_x as usize);
                    let keep = 255 - u32::from(over[3]);
                    for (under, over) in pixels[at..at + 4].iter_mut().zip(over) {
                        let sum = u32::from(*over) + (u32::from(*under) * keep + 127) / 255;
                        *under = sum.min(255) as u8;
                    }
                }
            }
        }
        // PNG keeps colour apart from alpha.
        for p in pixels.as_chunks_mut::<4>().0 {
            let alpha = u32::from(p[3]);
            for c in &mut p[..3] {
                let full = u32::from(*c) * 255 + alpha / 2;
                *c = full.checked_div(alpha).unwrap_or(0).min(255) as u8;
            }
        }
        let file = fs::File::create(self.out.join(format!("{:04}.png", self.pictures)))
            .expect("the picture can be saved");
        let mut png = png::Encoder::new(BufWriter::new(file), wide as u32, high as u32);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.write_header()
            .and_then(|mut w| w.write_image_data(&pixels))
            .expect("the picture can be saved");
        let points = |v: i32| v as f32 / DENSITY;
        self.boxes.push(format!(
            "[{:.3},{:.3},{:.3},{:.3}]",
            points(left),
            points(top),
            points(wide as i32),
            points(high as i32)
        ));
        self.pictures += 1;
    }

    /// Everything the video needs besides the pictures.
    pub fn finish(self) {
        let list = |items: &[String]| items.join(",\n");
        let json = format!(
            "{{\"rate\":{RATE},\"wide\":{WIDE},\"high\":{HIGH},\n\"cues\":[{}],\n\"joins\":[{}],\n\"names\":[{}],\n\"clicks\":[{}],\n\"boxes\":[{}],\n\"frames\":[{}]}}\n",
            list(&self.cues),
            list(&self.joins),
            list(&self.names),
            list(&self.clicks),
            list(&self.boxes),
            list(&self.frames),
        );
        fs::write(self.out.join("birds.json"), json).expect("the list can be saved");
        println!("{} frames, {} pictures", self.frame, self.pictures);
    }
}
