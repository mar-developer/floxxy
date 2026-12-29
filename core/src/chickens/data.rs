//! What the files in `chickens/` hold, and the checks they must pass.
//!
//! The build script uses this file too, so a mistake in a chicken file stops the
//! build and says which file and which field it is in. Nothing here may depend on
//! the rest of the core, apart from `maths`.

use crate::maths::{Vec3, mix};
use serde::Deserialize;
use std::ops::RangeInclusive;

/// Reads one body. `file` is only for the message if something is wrong.
pub(crate) fn body(file: &str, text: &str) -> Result<BodyShape, String> {
    let shape: BodyShape = parse(file, text)?;
    let mut check = Check::new(file);
    check.body(&shape);
    check.done(shape)
}

/// Reads one breed.
pub(crate) fn breed(file: &str, text: &str) -> Result<Breed, String> {
    let breed: Breed = parse(file, text)?;
    let mut check = Check::new(file);
    check.name("name", &breed.name);
    check.look("hen", &breed.hen);
    check.look("rooster", &breed.rooster);
    check.look("chick", &breed.chick);
    check.done(breed)
}

/// Puts the breeds in the order of their list, whatever order the files came
/// in, and checks them against each other.
pub(crate) fn in_order(mut breeds: Vec<(String, Breed)>) -> Result<Vec<Breed>, String> {
    breeds.sort_by(|(a_file, a), (b_file, b)| (a.order, a_file).cmp(&(b.order, b_file)));
    let mut names: Vec<(&str, &str)> = Vec::new();
    let mut breed_names: Vec<(&str, &str)> = Vec::new();
    for (index, (file, breed)) in breeds.iter().enumerate() {
        // Numbered without gaps, so a new breed can only go at the end.
        if breed.order as usize != index + 1 {
            return Err(format!(
                "chickens/breeds/{file}.toml: order: it is {}, and the next free number is {}",
                breed.order,
                index + 1
            ));
        }
        let chickens = [&breed.hen, &breed.rooster, &breed.chick].map(|look| &*look.name);
        unused(&mut breed_names, file, "name", &breed.name)?;
        for (field, name) in ["hen.name", "rooster.name", "chick.name"]
            .into_iter()
            .zip(chickens)
        {
            unused(&mut names, file, field, name)?;
        }
    }
    Ok(breeds.into_iter().map(|(_, breed)| breed).collect())
}

/// Checks that nothing in the list has this name yet, and adds it.
fn unused<'a>(
    names: &mut Vec<(&'a str, &'a str)>,
    file: &'a str,
    field: &str,
    name: &'a str,
) -> Result<(), String> {
    if let Some((_, other)) = names.iter().find(|(taken, _)| *taken == name) {
        return Err(format!(
            "chickens/breeds/{file}.toml: {field}: `{name}` is already used in {other}.toml"
        ));
    }
    names.push((name, file));
    Ok(())
}

fn parse<T: for<'a> Deserialize<'a>>(file: &str, text: &str) -> Result<T, String> {
    toml::from_str(text).map_err(|error| format!("{file}: {error}"))
}

/// Lengths and positions, in rig units. A rooster is 1.32 tall.
const LENGTH: RangeInclusive<f32> = 0.0..=4.0;
/// A length that something else is divided by, or that must show.
const SOLID: RangeInclusive<f32> = 0.005..=4.0;
const SPOT: RangeInclusive<f32> = -4.0..=4.0;
const SHARE: RangeInclusive<f32> = 0.0..=1.0;
const DEGREES: RangeInclusive<f32> = -360.0..=360.0;
/// How thin something pressed flat may be, as a share of its width.
const THIN: RangeInclusive<f32> = 0.05..=1.0;
const SIZE: RangeInclusive<f32> = 0.0..=3.0;
/// The most volumes, points or feathers in one list.
const MANY: usize = 64;

/// Collects everything that is wrong with one file.
struct Check<'a> {
    file: &'a str,
    wrong: Vec<String>,
}

impl<'a> Check<'a> {
    fn new(file: &'a str) -> Self {
        Self {
            file,
            wrong: Vec::new(),
        }
    }

    fn done<T>(self, value: T) -> Result<T, String> {
        if self.wrong.is_empty() {
            Ok(value)
        } else {
            Err(self.wrong.join("\n"))
        }
    }

    fn wrong(&mut self, field: &str, what: impl std::fmt::Display) {
        self.wrong.push(format!("{}: {field}: {what}", self.file));
    }

    /// Checks one number. One that is not real is in no range.
    fn number(&mut self, field: &str, number: f32, range: RangeInclusive<f32>) {
        if !range.contains(&number) {
            let (from, to) = (range.start(), range.end());
            self.wrong(field, format!("{number} is not from {from} to {to}"));
        }
    }

    fn numbers(&mut self, field: &str, numbers: &[f32], range: RangeInclusive<f32>) {
        for number in numbers {
            self.number(field, *number, range.clone());
        }
    }

    fn spot(&mut self, field: &str, spot: Vec3) {
        self.numbers(field, &[spot.x, spot.y, spot.z], SPOT);
    }

    fn count(&mut self, field: &str, count: usize, range: RangeInclusive<usize>) {
        if !range.contains(&count) {
            let (from, to) = (range.start(), range.end());
            self.wrong(field, format!("there are {count}, not {from} to {to}"));
        }
    }

    fn name(&mut self, field: &str, name: &str) {
        if name.trim() != name || name.is_empty() {
            self.wrong(field, "it is empty or has a space at an end");
        }
        if name.chars().any(char::is_control) {
            self.wrong(field, "it has a character that cannot be shown");
        }
        if name.chars().count() > 40 {
            self.wrong(field, "it is longer than 40 letters");
        }
    }

    fn look(&mut self, body: &str, look: &Look) {
        self.name(&format!("{body}.name"), &look.name);
        let sizes = &look.sizes;
        for (field, size, range) in [
            ("comb", sizes.comb, SIZE),
            ("wattles", sizes.wattles, SIZE),
            ("tail", sizes.tail, SIZE),
            ("cape", sizes.cape, SIZE),
            ("wings", sizes.wings, SIZE),
            ("fluff", sizes.fluff, SHARE),
            ("crest", sizes.crest, SIZE),
            ("leg_feathers", sizes.leg_feathers, SIZE),
            ("plump", sizes.plump, 0.5..=1.5),
            ("neck", sizes.neck, 0.3..=1.5),
            ("legs", sizes.legs, 0.4..=1.5),
            ("comb_flop", sizes.comb_flop, 0.0..=150.0),
            ("walnut", sizes.walnut, SIZE),
            ("earlobes", sizes.earlobes, SIZE),
            ("crest_sweep", sizes.crest_sweep, SHARE),
            ("muff", sizes.muff, SIZE),
            ("cushion", sizes.cushion, SIZE),
            ("bib", sizes.bib, SIZE),
        ] {
            self.number(&format!("{body}.sizes.{field}"), size, range);
        }
        if sizes.earlobes > 0.0 && look.colours.earlobe.is_none() {
            self.wrong(&format!("{body}.colours.earlobe"), "it is missing");
        }
        if sizes.comb_flop > 0.0 && sizes.comb == 0.0 {
            self.wrong(
                &format!("{body}.sizes.comb_flop"),
                format!("there is no comb to fall over, because {body}.sizes.comb is 0"),
            );
        }
    }

    fn lumps(&mut self, field: &str, lumps: &[Lump]) {
        self.count(field, lumps.len(), 1..=MANY);
        for lump in lumps {
            self.spot(field, lump.from);
            self.spot(field, lump.to);
            self.numbers(field, &lump.radius, SOLID);
        }
    }

    fn body(&mut self, shape: &BodyShape) {
        self.number("height", shape.height, 0.05..=4.0);

        self.spot("torso.pivot", shape.torso.pivot);
        self.number("torso.blend", shape.torso.blend, LENGTH);
        self.lumps("torso.volumes", &shape.torso.volumes);

        let neck = &shape.neck;
        self.spot("neck.base", neck.base);
        self.spot("neck.direction", neck.direction);
        self.numbers("neck.radius", &neck.radius, SOLID);
        self.number("neck.bow", neck.bow, 0.0..=2.0);
        self.number("neck.reach", neck.reach, SOLID);
        if neck.direction.length() < 0.01 {
            self.wrong("neck.direction", "it points nowhere");
        }

        let head = &shape.head;
        self.spot("head.rest", head.rest);
        self.lumps("head.volumes", &head.volumes);
        self.spot("head.join", head.join);
        self.spot("head.beak.at", head.beak.at);
        self.number("head.beak.length", head.beak.length, SOLID);
        self.number("head.beak.droop", head.beak.droop, SPOT);
        self.number("head.beak.radius", head.beak.radius, SOLID);
        self.spot("head.eye.at", head.eye.at);
        self.number("head.eye.radius", head.eye.radius, SOLID);
        self.number("head.eye.glint", head.eye.glint, SHARE);
        if let Some(face) = &head.face {
            self.spot("head.face.from", face.from);
            self.spot("head.face.to", face.to);
            self.numbers("head.face.radius", &face.radius, LENGTH);
        }
        if (head.rest - neck.base).length() > neck.reach {
            self.wrong("head.rest", "the neck does not reach that far");
        }

        self.count("comb", shape.comb.len(), 0..=MANY);
        for spike in &shape.comb {
            self.numbers("comb.from", &spike.from, SPOT);
            self.numbers("comb.to", &spike.to, SPOT);
            self.numbers("comb.radius", &spike.radius, LENGTH);
        }
        self.spot("wattles.at", shape.wattles.at);
        self.number("wattles.length", shape.wattles.length, LENGTH);
        self.numbers("wattles.radius", &shape.wattles.radius, LENGTH);

        let cape = &shape.cape;
        self.count("cape.feathers", cape.feathers, 0..=MANY);
        self.number("cape.start", cape.start, SHARE);
        self.numbers("cape.flare", &cape.flare, LENGTH);
        self.number("cape.drop", cape.drop, SPOT);
        self.number("cape.back", cape.back, SPOT);
        self.numbers("cape.width", &cape.width, LENGTH);

        let wing = &shape.wing;
        self.spot("wing.shoulder", wing.shoulder);
        self.number("wing.arm", wing.arm, LENGTH);
        self.numbers("wing.arm_radius", &wing.arm_radius, LENGTH);
        self.count("wing.feathers", wing.feathers, 0..=MANY);
        self.count("wing.flight_from", wing.flight_from, 0..=wing.feathers);
        self.numbers("wing.length", &wing.length, LENGTH);
        self.numbers("wing.width", &wing.width, LENGTH);
        self.number("wing.hang", wing.hang, DEGREES);
        self.number("wing.slope", wing.slope, DEGREES);
        self.number("wing.folded_arm", wing.folded_arm, SHARE);
        self.number("wing.gather", wing.gather, DEGREES);

        let tail = &shape.tail;
        self.spot("tail.root", tail.root);
        self.number("tail.fan", tail.fan, DEGREES);
        self.number("tail.thin", tail.thin, THIN);
        self.count("tail.feathers", tail.feathers.len(), 0..=MANY);
        for feather in &tail.feathers {
            self.number("tail.feathers.side", feather.side, SHARE);
            self.number("tail.feathers.rise", feather.rise, DEGREES);
            self.number("tail.feathers.curl", feather.curl, DEGREES);
            self.number("tail.feathers.length", feather.length, SOLID);
            self.numbers("tail.feathers.width", &feather.width, LENGTH);
        }

        let leg = &shape.leg;
        self.spot("leg.hip", leg.hip);
        self.number("leg.thigh", leg.thigh, SOLID);
        self.number("leg.shank", leg.shank, SOLID);
        self.numbers("leg.thigh_radius", &leg.thigh_radius, LENGTH);
        self.number("leg.covered", leg.covered, SHARE);
        self.number("leg.shank_radius", leg.shank_radius, LENGTH);
        self.numbers("leg.stance", &leg.stance, SPOT);
        self.number("leg.toe", leg.toe, LENGTH);
        self.number("leg.toe_radius", leg.toe_radius, LENGTH);
        let [ahead, aside] = leg.stance;
        let far = (Vec3::from([ahead, aside, 0.0]) - leg.hip).length();
        if far > leg.thigh + leg.shank || far < (leg.thigh - leg.shank).abs() {
            self.wrong("leg.stance", "the leg does not reach the ground there");
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Breed {
    pub(crate) name: String,
    /// Where the breed comes in the list, counted from 1. It never changes,
    /// because the apps remember a chicken by its place in the list.
    pub(crate) order: u32,
    pub(crate) hen: Look,
    pub(crate) rooster: Look,
    pub(crate) chick: Look,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Look {
    pub(crate) name: String,
    pub(crate) colours: Colours,
    #[serde(default)]
    pub(crate) sizes: Sizes,
}

/// Red, green and blue, written `#rrggbb` in the files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct Colour(pub(crate) [u8; 3]);

impl TryFrom<String> for Colour {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let wrong = || format!("`{text}` is not a colour; write it like #8a3b1e");
        let digits = text.strip_prefix('#').ok_or_else(wrong)?;
        // Checked by hand, because reading a number would let `+12345` through.
        if digits.len() != 6 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return Err(wrong());
        }
        let value = u32::from_str_radix(digits, 16).map_err(|_| wrong())?;
        let [_, r, g, b] = value.to_be_bytes();
        Ok(Self([r, g, b]))
    }
}

/// The colours of one chicken.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Colours {
    pub(crate) body: Colour,
    /// Head, neck and the feathers that drape from it.
    pub(crate) cape: Colour,
    pub(crate) wing: Colour,
    /// The long feathers at the end of the wing.
    pub(crate) flight: Colour,
    pub(crate) tail: Colour,
    /// Comb and wattles.
    pub(crate) comb: Colour,
    /// The bare skin round the eye.
    pub(crate) face: Colour,
    pub(crate) beak: Colour,
    pub(crate) leg: Colour,
    pub(crate) eye: Colour,
    /// The speck of light in the eye.
    pub(crate) glint: Colour,
    pub(crate) crest: Colour,
    /// The skin below the ear, for a breed that shows it. See `Sizes::earlobes`.
    pub(crate) earlobe: Option<Colour>,
}

/// How big a breed's parts are. 1 is the size drawn for the body, except for
/// those from `fluff` on, which a chicken only has if its breed asks for them.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub(crate) struct Sizes {
    pub(crate) comb: f32,
    pub(crate) wattles: f32,
    pub(crate) tail: f32,
    pub(crate) cape: f32,
    pub(crate) wings: f32,
    /// How round the body is.
    pub(crate) plump: f32,
    /// How far the head is held from the body.
    pub(crate) neck: f32,
    /// How long the legs are. The rest of the chicken comes down with them.
    pub(crate) legs: f32,
    /// Loose feathers that make the whole chicken rounder, from 0 to 1.
    pub(crate) fluff: f32,
    /// A pom-pom on top of the head.
    pub(crate) crest: f32,
    /// Feathers down the legs and over the feet.
    pub(crate) leg_feathers: f32,
    /// How far the comb falls over to the left, in degrees.
    pub(crate) comb_flop: f32,
    /// A low round comb on the brow, in place of one with points.
    pub(crate) walnut: f32,
    pub(crate) earlobes: f32,
    /// How far back the crest is swept, from 0 (a ball) to 1.
    pub(crate) crest_sweep: f32,
    /// Fluffy cheeks.
    pub(crate) muff: f32,
    /// A round cushion where the tail would be.
    pub(crate) cushion: f32,
    /// A patch over face, breast and belly, in the colour of the cape. For a
    /// body that has no cape.
    pub(crate) bib: f32,
}

impl BodyShape {
    /// This body with the build a breed asks for.
    pub(crate) fn built(&self, sizes: &Sizes) -> Self {
        let mut shape = self.clone();
        // Left alone at 1, so that not even the last digit changes.
        if sizes.plump != 1.0 {
            for lump in &mut shape.torso.volumes {
                lump.radius = lump.radius.map(|radius| radius * sizes.plump);
            }
            shape.neck.radius[0] *= sizes.plump;
            shape.wing.shoulder.y *= sizes.plump;
        }
        if sizes.neck != 1.0 {
            let rest = shape.neck.base.mix(shape.head.rest, sizes.neck);
            shape.height += rest.z - shape.head.rest.z;
            shape.head.rest = rest;
        }
        if sizes.legs != 1.0 {
            let leg = &mut shape.leg;
            let lower = leg.hip.z * (1.0 - sizes.legs);
            shape.height -= lower;
            leg.thigh *= sizes.legs;
            leg.shank *= sizes.legs;
            // The feet keep their angle to the hips, or a stride would be too long.
            leg.stance[0] = mix(leg.hip.x, leg.stance[0], sizes.legs);
            leg.stance[1] = mix(leg.hip.y, leg.stance[1], sizes.legs);
            for lump in &mut shape.torso.volumes {
                lump.from.z -= lower;
                lump.to.z -= lower;
            }
            for spot in [
                &mut shape.torso.pivot,
                &mut shape.neck.base,
                &mut shape.head.rest,
                &mut shape.wing.shoulder,
                &mut shape.tail.root,
                &mut leg.hip,
            ] {
                spot.z -= lower;
            }
        }
        shape
    }
}

impl Default for Sizes {
    fn default() -> Self {
        Self {
            comb: 1.0,
            wattles: 1.0,
            tail: 1.0,
            cape: 1.0,
            wings: 1.0,
            plump: 1.0,
            neck: 1.0,
            legs: 1.0,
            fluff: 0.0,
            crest: 0.0,
            leg_feathers: 0.0,
            comb_flop: 0.0,
            walnut: 0.0,
            earlobes: 0.0,
            crest_sweep: 0.0,
            muff: 0.0,
            cushion: 0.0,
            bib: 0.0,
        }
    }
}

/// The proportions of a body. The files in `chickens/bodies/` explain each one.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BodyShape {
    pub(crate) height: f32,
    pub(crate) torso: Torso,
    pub(crate) neck: Neck,
    pub(crate) head: Head,
    pub(crate) comb: Vec<Spike>,
    pub(crate) wattles: Wattles,
    pub(crate) cape: Cape,
    pub(crate) wing: Wing,
    pub(crate) tail: Tail,
    pub(crate) leg: Leg,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Lump {
    pub(crate) from: Vec3,
    pub(crate) to: Vec3,
    pub(crate) radius: [f32; 2],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Torso {
    pub(crate) pivot: Vec3,
    pub(crate) blend: f32,
    pub(crate) volumes: Vec<Lump>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Neck {
    pub(crate) base: Vec3,
    pub(crate) direction: Vec3,
    pub(crate) radius: [f32; 2],
    pub(crate) bow: f32,
    pub(crate) reach: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Head {
    pub(crate) rest: Vec3,
    pub(crate) volumes: Vec<Lump>,
    pub(crate) join: Vec3,
    pub(crate) beak: Beak,
    pub(crate) eye: Eye,
    pub(crate) face: Option<Face>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Beak {
    pub(crate) at: Vec3,
    pub(crate) length: f32,
    pub(crate) droop: f32,
    pub(crate) radius: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Eye {
    pub(crate) at: Vec3,
    pub(crate) radius: f32,
    pub(crate) glint: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Face {
    pub(crate) from: Vec3,
    pub(crate) to: Vec3,
    pub(crate) radius: [f32; 2],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Spike {
    pub(crate) from: [f32; 2],
    pub(crate) to: [f32; 2],
    pub(crate) radius: [f32; 2],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Wattles {
    pub(crate) at: Vec3,
    pub(crate) length: f32,
    pub(crate) radius: [f32; 2],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Cape {
    pub(crate) feathers: usize,
    pub(crate) start: f32,
    pub(crate) flare: [f32; 2],
    pub(crate) drop: f32,
    pub(crate) back: f32,
    pub(crate) width: [f32; 3],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Wing {
    pub(crate) shoulder: Vec3,
    pub(crate) arm: f32,
    pub(crate) arm_radius: [f32; 2],
    pub(crate) feathers: usize,
    pub(crate) flight_from: usize,
    pub(crate) length: [f32; 2],
    pub(crate) width: [f32; 3],
    pub(crate) hang: f32,
    pub(crate) slope: f32,
    pub(crate) folded_arm: f32,
    pub(crate) gather: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tail {
    pub(crate) root: Vec3,
    pub(crate) fan: f32,
    pub(crate) thin: f32,
    pub(crate) feathers: Vec<TailFeather>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TailFeather {
    pub(crate) side: f32,
    pub(crate) rise: f32,
    pub(crate) curl: f32,
    pub(crate) length: f32,
    pub(crate) width: [f32; 3],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Leg {
    pub(crate) hip: Vec3,
    pub(crate) thigh: f32,
    pub(crate) shank: f32,
    pub(crate) thigh_radius: [f32; 2],
    pub(crate) covered: f32,
    pub(crate) shank_radius: f32,
    pub(crate) stance: [f32; 2],
    pub(crate) toe: f32,
    pub(crate) toe_radius: f32,
}
