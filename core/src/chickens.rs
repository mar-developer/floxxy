//! The chickens: bodies, breeds and names, read from the data files in
//! `chickens/`.
//!
//! The files are built into the core. `build.rs` lists them, so a new breed is
//! a new file in `chickens/breeds/` and no code.

use crate::volume::Paint;

mod data;

pub(crate) use data::{Beak, BodyShape, Colour, Colours, Lump, Sizes, Spike, TailFeather};

/// `(file name, contents)` for every body and every breed, in name order.
mod files {
    include!(concat!(env!("OUT_DIR"), "/chicken_files.rs"));
}

/// The three bodies a chicken can have.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// Round, with a big head and tiny wings.
    Chick,
    /// Plump, with a small head and an upright tail.
    Hen,
    /// Tall and proud, with a big comb and long tail feathers.
    Rooster,
}

impl Body {
    /// Every body, from the smallest to the largest.
    pub const ALL: [Self; 3] = [Self::Chick, Self::Hen, Self::Rooster];

    /// The word for it: `chick`, `hen` or `rooster`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Chick => "chick",
            Self::Hen => "hen",
            Self::Rooster => "rooster",
        }
    }
}

/// One character the user can pick: a body in a breed, with its own name.
#[derive(Clone, Debug)]
pub struct Chicken {
    /// The chicken's own name, such as `Ruby`.
    pub name: String,
    /// The breed, such as `Rhode Island Red`.
    pub breed: String,
    /// Which body it has.
    pub body: Body,
    pub(crate) shape: BodyShape,
    pub(crate) colours: Colours,
    pub(crate) sizes: Sizes,
}

/// Every chicken there is: breed by breed, and hen, rooster, chick in each. New
/// breeds only ever go at the end, so a chicken's place in the list can be kept.
pub fn chickens() -> Vec<Chicken> {
    // The build script has read the same files with the same checks, or there
    // would be no core. So there is always a list, and never a crash.
    read(files::BODIES, files::BREEDS).unwrap_or_default()
}

fn read(bodies: &[(&str, &str)], breeds: &[(&str, &str)]) -> Result<Vec<Chicken>, String> {
    let shape = |body: Body| {
        let (name, text) = bodies
            .iter()
            .find(|(name, _)| *name == body.name())
            .ok_or_else(|| format!("chickens/bodies/{}.toml is missing", body.name()))?;
        data::body(&format!("chickens/bodies/{name}.toml"), text)
    };
    let (hen, rooster, chick) = (
        shape(Body::Hen)?,
        shape(Body::Rooster)?,
        shape(Body::Chick)?,
    );

    let mut read = Vec::new();
    for (file, text) in breeds {
        let breed = data::breed(&format!("chickens/breeds/{file}.toml"), text)?;
        read.push((file.to_string(), breed));
    }

    let mut chickens = Vec::new();
    for breed in data::in_order(read)? {
        for (body, shape, look) in [
            (Body::Hen, &hen, breed.hen),
            (Body::Rooster, &rooster, breed.rooster),
            (Body::Chick, &chick, breed.chick),
        ] {
            chickens.push(Chicken {
                name: look.name,
                breed: breed.name.clone(),
                body,
                shape: shape.built(&look.sizes),
                colours: look.colours,
                sizes: look.sizes,
            });
        }
    }
    Ok(chickens)
}

impl Colours {
    pub(crate) fn of(&self, paint: Paint) -> Colour {
        match paint {
            Paint::Body => self.body,
            Paint::Cape => self.cape,
            Paint::Wing => self.wing,
            Paint::Flight => self.flight,
            Paint::Tail => self.tail,
            Paint::Comb => self.comb,
            Paint::Face => self.face,
            Paint::Beak => self.beak,
            Paint::Leg => self.leg,
            Paint::Crest => self.crest,
            Paint::Eye => self.eye,
            Paint::Glint => self.glint,
            // Nothing is painted with it unless the breed has one.
            Paint::Earlobe => self.earlobe.unwrap_or(self.face),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_reads() {
        if let Err(problem) = read(files::BODIES, files::BREEDS) {
            panic!("{problem}");
        }
    }

    #[test]
    fn the_first_three_are_the_rhode_island_reds() {
        let found: Vec<_> = chickens()
            .into_iter()
            .take(3)
            .map(|chicken| (chicken.name, chicken.breed, chicken.body))
            .collect();
        let red = || "Rhode Island Red".to_string();

        assert_eq!(
            found,
            [
                ("Ruby".to_string(), red(), Body::Hen),
                ("Rusty".to_string(), red(), Body::Rooster),
                ("Penny".to_string(), red(), Body::Chick),
            ]
        );
    }

    /// The chickens that have been released, by breed: hen, rooster, chick. The
    /// apps save a chicken as its place in the list, so these never move. Add a
    /// new breed here when it is released.
    const RELEASED: [(&str, [&str; 3]); 4] = [
        ("Rhode Island Red", ["Ruby", "Rusty", "Penny"]),
        ("White Leghorn", ["Pearl", "Duke", "Dot"]),
        ("Black Australorp", ["Olive", "Onyx", "Pepper"]),
        ("Silkie", ["Mochi", "Biscuit", "Puff"]),
    ];

    /// Only looks at the start of the list, so that a new breed can follow.
    fn check_released(all: &[Chicken]) {
        let released = RELEASED
            .iter()
            .flat_map(|(breed, names)| names.map(|name| (*breed, name)));
        for (place, wanted) in released.enumerate() {
            let chicken = &all[place];
            assert_eq!((&*chicken.breed, &*chicken.name), wanted, "at {place}");
        }
    }

    /// What must hold for every chicken in the list, however many there are.
    fn check_list(all: &[Chicken]) {
        assert_eq!(all.len() % 3, 0);
        for breed in all.chunks(3) {
            assert!(breed.iter().all(|chicken| chicken.breed == breed[0].breed));
            let bodies: Vec<_> = breed.iter().map(|chicken| chicken.body).collect();
            assert_eq!(bodies, [Body::Hen, Body::Rooster, Body::Chick]);
        }
        let unique = |mut names: Vec<&str>| {
            let count = names.len();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), count);
        };
        unique(all.iter().map(|chicken| &*chicken.name).collect());
        unique(all.chunks(3).map(|breed| &*breed[0].breed).collect());
    }

    #[test]
    fn released_chickens_keep_their_places() {
        check_released(&chickens());
    }

    #[test]
    fn every_breed_has_its_three_and_no_name_is_used_twice() {
        check_list(&chickens());
    }

    #[test]
    fn one_more_breed_after_all_there_are_changes_nothing_before_it() {
        let before = chickens();
        let order = format!("order = {}", files::BREEDS.len() + 1);
        // Names that no real breed will have.
        let next = blue()
            .replace("order = 2", &order)
            .replace("Test Blue", "(one more)")
            .replace("Skye", "(its hen)")
            .replace("Slate", "(its rooster)")
            .replace("Drop", "(its chick)");
        // Its file comes first by name, and still it goes at the end.
        let mut breeds = vec![("a-blue", &*next)];
        breeds.extend(files::BREEDS);

        let all = read(files::BODIES, &breeds).unwrap();
        check_released(&all);
        check_list(&all);
        assert_eq!(all.len(), before.len() + 3);
        for (now, before) in all.iter().zip(&before) {
            assert_eq!(format!("{now:?}"), format!("{before:?}"));
        }
        assert_eq!(all[before.len()].name, "(its hen)");
    }

    /// Down to the last bit, so that a body drawn as it is stays as approved.
    #[test]
    fn a_breed_that_asks_for_no_build_has_the_body_as_it_is() {
        let body = data::body("hen.toml", file(files::BODIES, "hen")).unwrap();
        let built = body.built(&Sizes::default());
        assert_eq!(format!("{built:?}"), format!("{body:?}"));
    }

    #[test]
    fn shorter_legs_bring_the_whole_chicken_down() {
        let body = data::body("hen.toml", file(files::BODIES, "hen")).unwrap();
        let sizes = Sizes {
            legs: 0.8,
            ..Sizes::default()
        };
        let built = body.built(&sizes);
        let lower = 0.2 * body.leg.hip.z;
        for (now, before) in [
            (built.height, body.height),
            (built.leg.hip.z, body.leg.hip.z),
            (built.torso.pivot.z, body.torso.pivot.z),
            (built.head.rest.z, body.head.rest.z),
            (built.wing.shoulder.z, body.wing.shoulder.z),
            (built.tail.root.z, body.tail.root.z),
        ] {
            assert!((before - now - lower).abs() < 1e-5, "{before} to {now}");
        }
    }

    #[test]
    fn earlobes_need_a_colour() {
        let red = file(files::BREEDS, "rhode-island-red");
        let lobes = red.replace("[hen.colours]", "[hen.sizes]\nearlobes = 1\n[hen.colours]");
        let error = data::breed("red.toml", &lobes).err().unwrap();
        assert_eq!(error, "red.toml: hen.colours.earlobe: it is missing");
    }

    #[test]
    fn a_comb_that_is_not_there_cannot_fall_over() {
        let red = file(files::BREEDS, "rhode-island-red");
        for (sizes, fine) in [
            ("comb = 0\ncomb_flop = 105", false),
            ("comb = 0", true),
            ("comb_flop = 105", true),
        ] {
            let text = red.replace(
                "[hen.colours]",
                &format!("[hen.sizes]\n{sizes}\n[hen.colours]"),
            );
            let error = data::breed("red.toml", &text).err();
            let wrong = "red.toml: hen.sizes.comb_flop: there is no comb to fall over, because \
                         hen.sizes.comb is 0";
            assert_eq!(error.as_deref(), (!fine).then_some(wrong));
        }
    }

    fn file(files: &[(&'static str, &'static str)], name: &str) -> &'static str {
        files.iter().find(|(file, _)| *file == name).unwrap().1
    }

    /// A second breed, made from the Rhode Island Red.
    fn blue() -> String {
        file(files::BREEDS, "rhode-island-red")
            .replace("order = 1", "order = 2")
            .replace("Rhode Island Red", "Test Blue")
            .replace("Ruby", "Skye")
            .replace("Rusty", "Slate")
            .replace("Penny", "Drop")
    }

    #[test]
    fn a_new_breed_is_only_a_new_file() {
        let red = file(files::BREEDS, "rhode-island-red");
        let blue = blue();
        // Whatever its file is called, and whatever order the files come in.
        for name in ["a-blue", "zz-blue"] {
            for mut breeds in [
                vec![(name, &*blue), ("rhode-island-red", red)],
                vec![("rhode-island-red", red), (name, &*blue)],
            ] {
                for _ in 0..2 {
                    let all = read(files::BODIES, &breeds).unwrap();
                    let names: Vec<_> = all.iter().map(|chicken| &*chicken.name).collect();
                    assert_eq!(names, ["Ruby", "Rusty", "Penny", "Skye", "Slate", "Drop"]);
                    assert_eq!(all[3].breed, "Test Blue");
                    breeds.reverse();
                }
            }
        }
    }

    #[test]
    fn breeds_cannot_share_a_place_or_a_name() {
        let red = file(files::BREEDS, "rhode-island-red");
        for (from, to, field) in [
            (
                "order = 2",
                "order = 1",
                "order: it is 1, and the next free number is 2",
            ),
            (
                "order = 2",
                "order = 4",
                "order: it is 4, and the next free number is 2",
            ),
            (
                "order = 2",
                "order = 0",
                "order: it is 0, and the next free number is 1",
            ),
            (
                "Test Blue",
                "Rhode Island Red",
                "name: `Rhode Island Red` is already used",
            ),
            ("Slate", "Penny", "rooster.name: `Penny` is already used"),
        ] {
            let blue = blue().replace(from, to);
            let breeds = [("rhode-island-red", red), ("zz-blue", &*blue)];
            let error = read(files::BODIES, &breeds).unwrap_err();
            assert!(error.contains(field), "{error}");
        }
    }

    #[test]
    fn mistakes_name_the_file_and_the_field() {
        let hen = file(files::BODIES, "hen");
        for (from, to, field) in [
            ("height = 1.0", "height = 0.0", "height"),
            ("height = 1.0", "height = nan", "height"),
            ("blend = 0.14", "blend = -inf", "torso.blend"),
            (
                "direction = [0.45, 0.0, 0.9]",
                "direction = [0, 0, 0]",
                "neck.direction",
            ),
            ("reach = 0.6", "reach = 0.1", "head.rest"),
            (
                "rest = [0.29, 0.0, 0.82]",
                "rest = [0.29, nan, 0.82]",
                "head.rest",
            ),
            ("glint = 0.36", "glint = 3.6", "head.eye.glint"),
            ("feathers = 12", "feathers = 4000000000", "cape.feathers"),
            ("flight_from = 5", "flight_from = 9", "wing.flight_from"),
            ("thin = 0.55", "thin = 0.0", "tail.thin"),
            (
                "rise = 72, curl = 0",
                "rise = 72, curl = 1e30",
                "tail.feathers.curl",
            ),
            ("thigh = 0.135", "thigh = 0.0", "leg.thigh"),
            ("shank = 0.195", "shank = -0.195", "leg.shank"),
            ("stance = [0.03, 0.1]", "stance = [0.9, 0.1]", "leg.stance"),
        ] {
            assert!(hen.contains(from), "{from}");
            let error = data::body("hen.toml", &hen.replace(from, to)).unwrap_err();
            let start = format!("hen.toml: {field}: ");
            assert!(
                error.lines().any(|line| line.starts_with(&start)),
                "{error}"
            );
        }

        let volumes = |table: &str| {
            let start = hen.find("volumes = [").unwrap();
            let start = if table == "head" {
                start + 1 + hen[start + 1..].find("volumes = [").unwrap()
            } else {
                start
            };
            let end = start
                + hen[start..]
                    .find("}]")
                    .or(hen[start..].find("\n]"))
                    .unwrap()
                + 2;
            let end = if table == "head" {
                end
            } else {
                start + hen[start..].find("\n]").unwrap() + 2
            };
            format!("{}volumes = []{}", &hen[..start], &hen[end..])
        };
        for table in ["torso", "head"] {
            let error = data::body("hen.toml", &volumes(table)).unwrap_err();
            let expected = format!("hen.toml: {table}.volumes: there are 0, not 1 to 64");
            assert_eq!(error, expected);
        }

        // A field that is missing or that nobody knows, with the line it is on.
        let error = data::body("hen.toml", &hen.replace("bow = ", "bend = ")).unwrap_err();
        assert!(error.contains("hen.toml") && error.contains("`bend`") && error.contains("line"));

        let red = file(files::BREEDS, "rhode-island-red");
        for (from, to, field) in [
            ("\"Ruby\"", "\"\"", "hen.name"),
            ("\"Rusty\"", "\"Rus\\u0000ty\"", "rooster.name"),
            (
                "[chick.colours]",
                "[chick.sizes]\nfluff = 7\n[chick.colours]",
                "chick.sizes.fluff",
            ),
        ] {
            let error = data::breed("red.toml", &red.replace(from, to))
                .err()
                .unwrap();
            assert!(
                error.starts_with(&format!("red.toml: {field}: ")),
                "{error}"
            );
        }
        let error = data::breed("red.toml", &red.replace("#8f3d20", "#+f3d20"))
            .err()
            .unwrap();
        assert!(error.contains("red.toml") && error.contains("`#+f3d20` is not a colour"));
    }

    #[test]
    fn colours_are_checked() {
        assert_eq!(
            Colour::try_from("#8a3b1e".to_string()),
            Ok(Colour([0x8a, 0x3b, 0x1e]))
        );
        assert!(Colour::try_from("russet".to_string()).is_err());
        for wrong in ["#8a3b1", "#+12345", "#8a3b1é", "8a3b1e", "#8a3b1e0"] {
            assert!(Colour::try_from(wrong.to_string()).is_err(), "{wrong}");
        }
    }
}
