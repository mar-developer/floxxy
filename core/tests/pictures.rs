//! Checks that chickens look exactly as they did when they were last approved,
//! and the same on every system.
//!
//! If a change to the look is meant, look at the new pictures with
//! `floxxy-studio`, and then store their checksums. That is a command of its own,
//! so that no test run can approve a change by accident:
//!
//! ```sh
//! cargo run --release -p floxxy-core --example store_checksums
//! ```

mod picture_set;

/// The approved checksums.
const STORED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/picture_set/checksums.txt"
);

#[test]
fn pictures_match_their_checksums() {
    let drawn = picture_set::list();
    let stored = std::fs::read_to_string(STORED).unwrap();
    assert_eq!(drawn.lines().count(), stored.lines().count());
    let changed: Vec<_> = drawn
        .lines()
        .zip(stored.lines())
        .filter(|(drawn, stored)| drawn != stored)
        .map(|(drawn, _)| drawn)
        .collect();
    assert!(
        changed.is_empty(),
        "{} pictures changed:\n{}",
        changed.len(),
        changed.join("\n")
    );
}

#[test]
fn drawing_twice_gives_the_same_picture() {
    let entry = picture_set::entries()[1];

    assert_eq!(entry.draw(), entry.draw());
}

#[test]
fn no_two_pictures_share_a_name() {
    let mut names: Vec<_> = picture_set::entries().iter().map(|e| e.name()).collect();
    let count = names.len();
    names.sort();
    names.dedup();

    assert_eq!(names.len(), count);
}

#[test]
fn a_picture_has_a_chicken_in_it_and_clear_edges() {
    for entry in picture_set::entries() {
        let drawing = entry.draw();
        let alpha = |x: usize, y: usize| drawing.pixels[(y * drawing.width + x) * 4 + 3];
        let solid = drawing
            .pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255);
        assert!(solid.count() > 200, "{} is empty", entry.name());

        // Nothing may be cut off at the edge.
        let (right, bottom) = (drawing.width - 1, drawing.height - 1);
        let across = (0..=right).flat_map(|x| [alpha(x, 0), alpha(x, bottom)]);
        let down = (0..=bottom).flat_map(|y| [alpha(0, y), alpha(right, y)]);
        assert!(across.chain(down).all(|a| a < 8), "{} is cut", entry.name());

        // Colours are stored already multiplied by how solid they are.
        let fits = |p: &[u8; 4]| p[..3].iter().all(|&colour| colour <= p[3]);
        assert!(
            drawing.pixels.as_chunks::<4>().0.iter().all(fits),
            "{}",
            entry.name()
        );
    }
}
