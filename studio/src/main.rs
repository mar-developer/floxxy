//! Draws chickens from the core into picture files, with no window.

mod canvas;
mod motion;
mod poses;

use canvas::{BLACK, CLEAR, Canvas, Colour, DARK, LIGHT, Result, WHITE, check_room, save_gif};
use floxxy_core::{Body, Drawing, Finish, Pose, Rig, Scratch, View, chickens, walk_in_place};
use std::collections::BTreeMap;
use std::f32::consts::PI;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const HELP: &str = "\
Draws Floxxy's chickens into picture files.

  floxxy-studio list                 names every chicken
  floxxy-studio still  --out A.png   one chicken in one pose
  floxxy-studio sheet  --out A.png   each body from 8 headings, on light and dark, and a
                                     row of all of them the way they stand on a desktop
  floxxy-studio turn   --out A.gif   one chicken turning while it walks on the spot
  floxxy-studio finishes --out A.png the three finishes, on light and dark
  floxxy-studio sizes  --out A.png   each body at real sizes from 48 to 128 points
  floxxy-studio lineup --out A.png   every chicken side by side, all to one scale as on a
                                     desktop, on white, light, dark and black
  floxxy-studio poses  --out A.png   one chicken in every sample pose
  floxxy-studio time                 how long pictures take to draw
  floxxy-studio motion --out DIR     behaviour loops and a labelled contact sheet
  floxxy-studio joined --out DIR     updated actions and picker turns
  floxxy-studio hatchling --out DIR  hatching, following and settling
  floxxy-studio time-motion          full step times in motion and at rest

Settings, with what they are when left out:

  --chicken ruby      a chicken's name
  --breed all         for sheet, finishes, sizes and lineup: only this breed
  --pose rest         rest, walk, run, peck, scratch, look, forage, settle, sleep,
                      startle, takeoff, fly, glide, land, crow or tug
  --heading 30        degrees: 0 faces right, 90 faces you, 180 left, 270 away
  --height 96         how tall it stands, in points (lineup: 64, for a usual hen)
  --density 2         pixels to a point
  --finish plain      plain, light or dark
  --background none   none, white, light, dark or black (turn: light)
  --frames 72         frames in one turn
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("floxxy-studio: {problem}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let mut words = std::env::args().skip(1);
    let command = words.next().unwrap_or_default();
    let settings = Settings::read(words)?;
    match command.as_str() {
        "list" => {
            for chicken in chickens() {
                println!(
                    "{:<8} {} {}",
                    chicken.name,
                    chicken.breed,
                    chicken.body.name()
                );
            }
            Ok(())
        }
        "still" => still(&settings),
        "sheet" => sheet(&settings),
        "turn" => turn(&settings),
        "finishes" => finishes(&settings),
        "sizes" => sizes(&settings),
        "lineup" => lineup(&settings),
        "poses" => pose_sheet(&settings),
        "time" => time(&settings),
        "motion" => motion::review(&settings.out()?),
        "time-motion" => motion::time(),
        "hatchling" => motion::hatchling(&settings.out()?),
        "joined" => motion::joined(&settings.out()?),
        "" | "help" | "--help" | "-h" => {
            print!("{HELP}");
            Ok(())
        }
        "version" | "--version" => {
            println!("floxxy-studio {}", floxxy_core::version());
            Ok(())
        }
        other => Err(format!("there is no `{other}` command; try `floxxy-studio help`").into()),
    }
}

/// The `--name value` pairs from the command line.
struct Settings(BTreeMap<String, String>);

impl Settings {
    fn read(mut words: impl Iterator<Item = String>) -> Result<Self> {
        const KNOWN: [&str; 10] = [
            "chicken",
            "breed",
            "pose",
            "heading",
            "height",
            "density",
            "finish",
            "background",
            "frames",
            "out",
        ];
        let mut settings = BTreeMap::new();
        while let Some(word) = words.next() {
            let name = word
                .strip_prefix("--")
                .filter(|name| KNOWN.contains(name))
                .ok_or_else(|| format!("`{word}` is not a setting"))?;
            let value = words
                .next()
                .ok_or_else(|| format!("{word} needs a value"))?;
            settings.insert(name.to_string(), value);
        }
        Ok(Self(settings))
    }

    fn word<'a>(&'a self, name: &str, otherwise: &'a str) -> &'a str {
        self.0.get(name).map_or(otherwise, String::as_str)
    }

    fn number(&self, name: &str, otherwise: f32, from: f32, to: f32) -> Result<f32> {
        let Some(text) = self.0.get(name) else {
            return Ok(otherwise);
        };
        text.parse()
            .ok()
            .filter(|number| (from..=to).contains(number))
            .ok_or_else(|| format!("--{name} must be a number from {from} to {to}").into())
    }

    fn height(&self, otherwise: f32) -> Result<f32> {
        self.number("height", otherwise, 8.0, 1000.0)
    }

    fn density(&self) -> Result<f32> {
        self.number("density", 2.0, 0.5, 8.0)
    }

    fn out(&self) -> Result<PathBuf> {
        let out = self.0.get("out").ok_or("say where to save it with --out")?;
        Ok(PathBuf::from(out))
    }

    fn rig(&self) -> Result<Rig> {
        let name = self.word("chicken", "ruby");
        chickens()
            .iter()
            .find(|chicken| chicken.name.eq_ignore_ascii_case(name))
            .map(Rig::new)
            .ok_or_else(|| format!("there is no chicken called `{name}`").into())
    }

    /// One rig for each body of each breed asked for.
    fn rigs(&self) -> Result<Vec<Rig>> {
        let breed = self.word("breed", "all");
        let rigs: Vec<Rig> = chickens()
            .iter()
            .filter(|chicken| breed == "all" || chicken.breed.eq_ignore_ascii_case(breed))
            .map(Rig::new)
            .collect();
        if rigs.is_empty() {
            return Err(format!("there is no breed called `{breed}`").into());
        }
        Ok(rigs)
    }

    fn finish(&self) -> Result<Finish> {
        match self.word("finish", "plain") {
            "plain" => Ok(Finish::Plain),
            "light" => Ok(Finish::LightKeyline),
            "dark" => Ok(Finish::DarkLine),
            other => Err(format!("`{other}` is not a finish").into()),
        }
    }

    fn background(&self, otherwise: &str) -> Result<Colour> {
        match self.word("background", otherwise) {
            "none" => Ok(CLEAR),
            "white" => Ok(WHITE),
            "light" => Ok(LIGHT),
            "dark" => Ok(DARK),
            "black" => Ok(BLACK),
            other => Err(format!("`{other}` is not a background").into()),
        }
    }
}

fn degrees(d: f32) -> f32 {
    d * PI / 180.0
}

/// How tall a chicken's breed is next to the usual build of its body, so that a
/// breed with short legs is drawn small, not blown up to the same height.
fn build(rig: &Rig) -> f32 {
    let usual = match rig.chicken().body {
        Body::Chick => 0.62,
        Body::Hen => 1.0,
        Body::Rooster => 1.32,
    };
    rig.height() / usual
}

/// How tall a chicken is drawn next to a hen that stands `hen` points tall.
/// On a sheet the bodies keep some of their real difference in size.
fn beside_hen(rig: &Rig, hen: f32) -> f32 {
    hen * build(rig)
        * match rig.chicken().body {
            Body::Chick => 0.72,
            Body::Hen => 1.0,
            Body::Rooster => 1.25,
        }
}

/// How tall a hen of the usual build stands on a desktop, in points, at the size
/// the apps start with.
const DESKTOP_HEN: f32 = 60.0;

/// Every chicken at the same number of points to a rig unit, as on a desktop. A
/// hen of the usual build stands `hen` points tall, a rooster is larger and a
/// chick smaller.
fn to_one_scale(
    rigs: &[Rig],
    hen: f32,
    density: f32,
    heading: f32,
    finish: Finish,
) -> Result<Vec<Drawing>> {
    let picture = |rig: &Rig| {
        let mut pose = rig.rest_pose();
        pose.heading = degrees(heading);
        let view = rig.view_for_height(hen * rig.height(), density);
        draw(rig, &pose, &view, finish)
    };
    rigs.iter().map(picture).collect()
}

fn draw(rig: &Rig, pose: &Pose, view: &View, finish: Finish) -> Result<Drawing> {
    let picture = rig.draw(pose, view, finish);
    if picture.is_empty() {
        return Err("that is too large to draw; try a smaller --height or --density".into());
    }
    Ok(picture)
}

fn still(settings: &Settings) -> Result<()> {
    let rig = settings.rig()?;
    let name = settings.word("pose", "rest");
    let mut pose = poses::pose(&rig, name).ok_or_else(|| format!("no pose called `{name}`"))?;
    pose.heading = degrees(settings.number("heading", 30.0, -720.0, 720.0)?);
    let view = rig.view_for_height(settings.height(96.0)?, settings.density()?);
    let picture = draw(&rig, &pose, &view, settings.finish()?)?;
    let mut canvas = Canvas::new(picture.width, picture.height, settings.background("none")?)?;
    canvas.lay(&picture, -picture.origin[0], -picture.origin[1]);
    save(&canvas, &settings.out()?)
}

fn sheet(settings: &Settings) -> Result<()> {
    let rigs = settings.rigs()?;
    let hen = settings.height(96.0)?;
    let (density, finish) = (settings.density()?, settings.finish()?);
    let cell = (hen * 2.1 * density) as usize;
    let row = |rig: &Rig| (beside_hen(rig, hen) * 1.7 * density) as usize;
    let desktop = to_one_scale(&rigs, DESKTOP_HEN, density, 30.0, finish)?;
    let reach = desktop.iter().fold(Reach::default(), Reach::with);
    let gap = (10.0 * density) as usize;
    let width = (cell * 8).max((reach.left + reach.right + gap) * rigs.len());
    let half = rigs.iter().map(row).sum::<usize>() + reach.height() + gap;
    let mut canvas = Canvas::new(width, half * 2, LIGHT)?;
    canvas.fill(0, half, width, half, DARK);

    let mut top = 0;
    for _ in [LIGHT, DARK] {
        for rig in &rigs {
            let view = rig.view_for_height(beside_hen(rig, hen), density);
            for turn in 0..8 {
                let mut pose = rig.rest_pose();
                pose.heading = degrees(45.0 * turn as f32);
                let picture = draw(rig, &pose, &view, finish)?;
                let x = cell * turn + cell / 2;
                canvas.lay(&picture, x as i32, (top + row(rig) * 4 / 5) as i32);
            }
            top += row(rig);
        }
        for (place, picture) in desktop.iter().enumerate() {
            let x = width / rigs.len() * place + gap / 2 + reach.left;
            canvas.lay(picture, x as i32, (top + gap / 2 + reach.up) as i32);
        }
        top += reach.height() + gap;
    }
    save(&canvas, &settings.out()?)
}

fn turn(settings: &Settings) -> Result<()> {
    let rig = settings.rig()?;
    let height = settings.height(128.0)?;
    let density = settings.density()?;
    let view = rig.view_for_height(height, density);
    let finish = settings.finish()?;
    let background = settings.background("light")?;
    let count = settings.number("frames", 72.0, 8.0, 720.0)? as usize;
    let side = (height * 1.85 * density) as usize;
    check_room(side, side, count)?;
    if side > usize::from(u16::MAX) {
        return Err("a GIF cannot be that large; try a smaller --height or --density".into());
    }

    let frames: Vec<Canvas> = (0..count)
        .map(|frame| {
            let t = frame as f32 / count as f32;
            // Five walk cycles in a turn.
            let mut pose = walk_in_place(&rig, t * 5.0);
            pose.heading = 2.0 * PI * t;
            let mut canvas = Canvas::new(side, side, background)?;
            let picture = draw(&rig, &pose, &view, finish)?;
            canvas.lay(&picture, side as i32 / 2, side as i32 * 4 / 5);
            Ok(canvas)
        })
        .collect::<Result<_>>()?;
    let out = settings.out()?;
    save_gif(&frames, 5, &out)?;
    println!("saved {} ({count} frames)", out.display());
    Ok(())
}

fn finishes(settings: &Settings) -> Result<()> {
    let rigs = settings.rigs()?;
    let hen = settings.height(96.0)?;
    let density = settings.density()?;
    let headings = [35.0, 145.0, 270.0];
    let cell = (hen * 1.65 * density) as usize;
    let tall = (hen * 1.9 * density) as usize;
    let across = rigs.len() * headings.len();
    let half = tall * Finish::ALL.len();
    let mut canvas = Canvas::new(cell * across, half * 2, LIGHT)?;
    canvas.fill(0, half, cell * across, half, DARK);
    for (row, finish) in Finish::ALL.iter().chain(&Finish::ALL).enumerate() {
        for column in 0..across {
            let rig = &rigs[column / headings.len()];
            let view = rig.view_for_height(beside_hen(rig, hen), density);
            let mut pose = rig.rest_pose();
            pose.heading = degrees(headings[column % headings.len()]);
            let picture = draw(rig, &pose, &view, *finish)?;
            let x = cell * column + cell / 2;
            let y = tall * row + tall * 6 / 7;
            canvas.lay(&picture, x as i32, y as i32);
        }
    }
    save(&canvas, &settings.out()?)
}

fn sizes(settings: &Settings) -> Result<()> {
    let rigs = settings.rigs()?;
    let (density, finish) = (settings.density()?, settings.finish()?);
    let points = [48.0, 64.0, 80.0, 96.0, 128.0];
    let headings = [20.0, 90.0, 205.0, 300.0];
    let mut rows = Vec::new();
    let mut kept = 0;
    for p in points {
        let mut row = Vec::new();
        for rig in &rigs {
            for heading in headings {
                let mut pose = rig.rest_pose();
                pose.heading = degrees(heading);
                let picture = draw(rig, &pose, &rig.view_for_height(p, density), finish)?;
                // Kept until the sheet is laid out, so they count together.
                kept += picture.pixels.len();
                check_room(kept / 4, 1, 1)?;
                row.push(picture);
            }
        }
        rows.push(row);
    }

    // Tails and combs reach different heights, so a row is as tall as what is in
    // it, and every column as wide as the widest picture.
    let gap = (8.0 * density) as usize;
    let columns = rows.iter().flatten().fold(Reach::default(), Reach::with);
    let column = columns.left + columns.right + gap;
    let row_of = |row: &Vec<Drawing>| row.iter().fold(Reach::default(), Reach::with);
    let half: usize = rows.iter().map(|row| row_of(row).height() + gap).sum();
    let width = column * rigs.len() * headings.len();
    let mut canvas = Canvas::new(width, half * 2, LIGHT)?;
    canvas.fill(0, half, width, half, DARK);
    let mut top = 0;
    for row in rows.iter().chain(&rows) {
        let reach = row_of(row);
        for (index, picture) in row.iter().enumerate() {
            let x = column * index + gap / 2 + columns.left;
            canvas.lay(picture, x as i32, (top + gap / 2 + reach.up) as i32);
        }
        top += reach.height() + gap;
    }
    save(&canvas, &settings.out()?)
}

/// Every chicken to one scale, in a row on each kind of background.
fn lineup(settings: &Settings) -> Result<()> {
    let rigs = settings.rigs()?;
    let (points, density) = (settings.height(64.0)?, settings.density()?);
    let (heading, finish) = (
        settings.number("heading", 30.0, -720.0, 720.0)?,
        settings.finish()?,
    );
    let row = to_one_scale(&rigs, points, density, heading, finish)?;
    let gap = (10.0 * density) as usize;
    let reach = row.iter().fold(Reach::default(), Reach::with);
    let (column, tall) = (reach.left + reach.right + gap, reach.height() + gap);
    let backgrounds = [WHITE, LIGHT, DARK, BLACK];
    let mut canvas = Canvas::new(column * row.len(), tall * backgrounds.len(), WHITE)?;
    for (index, background) in backgrounds.into_iter().enumerate() {
        canvas.fill(0, tall * index, canvas.width, tall, background);
        for (place, picture) in row.iter().enumerate() {
            let x = column * place + gap / 2 + reach.left;
            canvas.lay(
                picture,
                x as i32,
                (tall * index + gap / 2 + reach.up) as i32,
            );
        }
    }
    save(&canvas, &settings.out()?)
}

/// How far pictures go from the chicken's spot on the ground, in pixels.
#[derive(Clone, Copy, Default)]
struct Reach {
    left: usize,
    up: usize,
    right: usize,
    down: usize,
}

impl Reach {
    fn with(self, picture: &Drawing) -> Self {
        let [x, y] = picture.origin;
        let far = |edge: i32| edge.max(0) as usize;
        Self {
            left: self.left.max(far(-x)),
            up: self.up.max(far(-y)),
            right: self.right.max(far(x + picture.width as i32)),
            down: self.down.max(far(y + picture.height as i32)),
        }
    }

    fn height(self) -> usize {
        self.up + self.down
    }
}

fn pose_sheet(settings: &Settings) -> Result<()> {
    let rig = settings.rig()?;
    let height = settings.height(96.0)?;
    let view = rig.view_for_height(height, settings.density()?);
    let heading = degrees(settings.number("heading", 30.0, -720.0, 720.0)?);
    let cell = (height * 2.1 * view.density) as usize;
    let columns = 4;
    let rows = poses::NAMES.len().div_ceil(columns);
    let mut canvas = Canvas::new(cell * columns, cell * rows, settings.background("light")?)?;
    for (index, name) in poses::NAMES.iter().enumerate() {
        let mut pose: Pose = poses::pose(&rig, name).ok_or("a sample pose is missing")?;
        pose.heading = heading;
        let picture = draw(&rig, &pose, &view, settings.finish()?)?;
        let x = index % columns * cell + cell / 2;
        let y = index / columns * cell + cell * 4 / 5;
        canvas.lay(&picture, x as i32, y as i32);
    }
    save(&canvas, &settings.out()?)
}

fn save(canvas: &Canvas, out: &Path) -> Result<()> {
    canvas.save_png(out)?;
    println!(
        "saved {} ({} x {})",
        out.display(),
        canvas.width,
        canvas.height
    );
    Ok(())
}

/// Times whole pictures over a full walk and turn, on one processor core.
/// Times drawing: a turn on the spot while walking, at every size, and then the
/// largest pictures there are, with the wings spread.
fn time(settings: &Settings) -> Result<()> {
    println!("chicken  pose   points density  middle      slowest 1%  largest picture");
    let walks = [64.0, 96.0, 128.0].map(|points| [1.0, 2.0, 3.0].map(|d| ("walk", points, d)));
    let glides = [("glide", 128.0, 2.0), ("glide", 128.0, 3.0)];
    // As an app would: one drawing and one scratch, used again and again.
    let (mut scratch, mut picture) = (Scratch::default(), Drawing::default());
    for rig in settings.rigs()? {
        for (name, points, density) in walks.into_iter().flatten().chain(glides) {
            let view = rig.view_for_height(points, density);
            let finish = settings.finish()?;
            let mut times = Vec::new();
            let mut largest = (0, 0);
            for frame in 0..240 {
                let t = frame as f32 / 240.0;
                let mut pose = match name {
                    "walk" => walk_in_place(&rig, t * 5.0),
                    _ => poses::pose(&rig, name).ok_or("there is no such pose")?,
                };
                pose.heading = 2.0 * PI * t;
                let start = Instant::now();
                rig.draw_into(&pose, &view, finish, &mut scratch, &mut picture);
                std::hint::black_box(&picture);
                times.push(start.elapsed());
                if picture.width * picture.height > largest.0 * largest.1 {
                    largest = (picture.width, picture.height);
                }
            }
            times.sort();
            println!(
                "{:<8} {name:<6} {points:>6} {density:>6}x {:>8.3} ms {:>8.3} ms  {} x {}",
                rig.chicken().name,
                times[120].as_secs_f64() * 1e3,
                times[237].as_secs_f64() * 1e3,
                largest.0,
                largest.1
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_fit_in_the_room_they_are_given() {
        for chicken in chickens() {
            let rig = Rig::new(&chicken);
            let mut reach = Reach::default();
            let mut pictures = Vec::new();
            for turn in 0..8 {
                let mut pose = rig.rest_pose();
                pose.heading = degrees(45.0 * turn as f32);
                let view = rig.view_for_height(48.0, 1.0);
                pictures.push(rig.draw(&pose, &view, Finish::Plain));
                reach = reach.with(&pictures[turn]);
            }
            for picture in pictures {
                let left = reach.left as i32 + picture.origin[0];
                let top = reach.up as i32 + picture.origin[1];
                assert!(left >= 0 && top >= 0, "{}", chicken.name);
                assert!(left as usize + picture.width <= reach.left + reach.right);
                assert!(top as usize + picture.height <= reach.height());
            }
        }
    }
}
