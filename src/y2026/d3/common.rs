pub type Grid = Vec<Vec<char>>;

#[derive(PartialEq, Debug)]
pub struct Coords {
    pub y: usize,
    pub x: usize,
}

pub const VERTEX: char = '#';

pub fn string_to_grid(grid_string: &str) -> Grid {
    return grid_string
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect::<Grid>();
}

pub fn get_cell(grid: &Grid, coords: &Coords) -> char {
    assert!(coords.y < grid.len());
    assert!(grid.get(coords.y).is_some_and(|r| coords.x < r.len()));
    return *grid
        .get(coords.y)
        .and_then(|r| 
            r.get(coords.x))
        .expect("Reached for a point out of bounds");
}
