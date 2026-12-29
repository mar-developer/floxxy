//! Catalog indices are stable settings and command IDs. Display positions
//! are separate, since a breed can be incomplete or arrive out of order.
use crate::interface::ChickenInfo;
use floxxy_core::Body;

pub struct Grid {
    pub breeds: Vec<&'static str>,
    pub cells: Vec<usize>,
}

impl Grid {
    pub fn new(catalog: &[ChickenInfo]) -> Self {
        let mut breeds = vec![];
        let mut cells = vec![];
        for item in catalog {
            let row = breeds
                .iter()
                .position(|b| *b == item.breed)
                .unwrap_or_else(|| {
                    breeds.push(item.breed);
                    breeds.len() - 1
                });
            let column = match item.body {
                Body::Hen => 0,
                Body::Rooster => 1,
                Body::Chick => 2,
            };
            cells.push(3 * row + column);
        }
        Self { breeds, cells }
    }
    pub fn adjacent(&self, index: usize, delta: i32) -> Option<usize> {
        let mut cell = *self.cells.get(index)? as i32;
        let size = self.breeds.len() as i32 * 3;
        for _ in 0..size {
            cell = (cell + delta).rem_euclid(size);
            if let Some(i) = self.cells.iter().position(|&n| n == cell as usize) {
                return Some(i);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interface::ChickenId;

    fn catalog(count: usize) -> Vec<ChickenInfo> {
        (0..count)
            .map(|i| ChickenInfo {
                id: ChickenId(i as _),
                name: "Test",
                breed: ["A", "B", "C", "D", "E"][i / 3],
                body: [Body::Rooster, Body::Chick, Body::Hen][i % 3],
            })
            .collect()
    }
    #[test]
    fn three_with_missing_bodies() {
        let all = catalog(6);
        let grid = Grid::new(&[all[0], all[5], all[1]]);
        assert_eq!(grid.breeds, ["A", "B"]);
        assert_eq!(grid.cells, [1, 3, 2]);
        assert_eq!(grid.adjacent(0, -1), Some(1));
        assert_eq!(grid.adjacent(1, 3), Some(1));
        assert_eq!(Grid::new(&[]).adjacent(0, 1), None);
    }
    #[test]
    fn twelve_in_body_columns() {
        let grid = Grid::new(&catalog(12));
        assert_eq!(grid.breeds.len(), 4);
        assert_eq!(grid.cells, [1, 2, 0, 4, 5, 3, 7, 8, 6, 10, 11, 9]);
        assert_eq!(grid.adjacent(11, 3), Some(2));
    }
    #[test]
    fn fifteen_in_five_rows() {
        let grid = Grid::new(&catalog(15));
        assert_eq!(grid.breeds.len(), 5);
        assert_eq!(grid.cells[12..], [13, 14, 12]);
        assert_eq!(grid.adjacent(2, -3), Some(14));
    }
}
