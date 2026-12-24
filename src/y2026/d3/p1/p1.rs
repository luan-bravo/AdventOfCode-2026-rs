// grid as vec of vec of chars
// e.g. given a 4x4 grid
// check squares y,x
// checking based on 0,0
    // check square 0,0 0,1 1,0 1,1 (2x2)
    // check square 0,0 0,2 2,0 2,2 (3x3)
    // check square 0,0 0,3 3,0 3,3 (4x4)
// checking based on 0,1
    // check square 0,1 0,2 1,1 1,2 (2x2)
    // check square 0,1 0,3 3,1 3,3 (3x3)
// checking based on 0,2
    // check square 0,2 0,3 1,2 1,3 (2x2)
//
// checking based on 1,0
    // check square 1,0 1,1 2,0 2,1 (2x2)
    // check square 1,0 1,2 3,0 3,2 (3x3)
//
//
// for let x1=0; x1 < len-2; x1 ++ // len-2 because no squares can form with its top-left corner beign on the last column
    // for let max_y = x1+1; max_y <= len-1; max_y++

use crate::utils::read_or_panic;

type BytesGrid = Vec<Vec<char>>;

const VERTEX: char = '#';

fn string_to_grid(grid_string: &str) -> BytesGrid {
    return grid_string
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect::<BytesGrid>();
}

fn get_cell(grid: &BytesGrid, coords: &Coords) -> char {
    assert!(coords.y < grid.len());
    assert!(grid.get(coords.y).is_some_and(|r| coords.x < r.len()));

    return *grid
        .get(coords.y)
        .and_then(|r| 
            r.get(coords.x))
        .expect("Reached for a point out of bounds");
}

#[derive(PartialEq, Debug)]
struct Coords {
    y: usize,
    x: usize,
}

fn count_squares(grid: BytesGrid) -> u32 {
    let len = grid.len();
    let mut count: u32 = 0;
    // `len - 1 - 1 ` because no squares can form at the last row/column of the grid
    '_y: for y in 0..len-1 {
        'x: for x in 0..len-1 {
            'square_size: for square_size in 2..=len-x {

                if  y + square_size - 1 >= len {
                    continue 'x;
                }

                let top_left = Coords {x: x, y: y};
                if get_cell(&grid, &top_left) != VERTEX {
                    continue 'square_size;
                }

                let top_right = Coords {x: x + square_size - 1, y: y};
                if get_cell(&grid, &top_right) != VERTEX {
                    continue 'square_size;
                }

                let bottom_left = Coords {x: x, y: y + square_size - 1};
                if get_cell(&grid, &bottom_left) != VERTEX {
                    continue 'square_size;
                }

                let bottom_right = Coords {x: x + square_size - 1, y: y + square_size - 1};
                if get_cell(&grid, &bottom_right) != VERTEX {
                    continue 'square_size;
                }

                count += 1;
            }
        }
    }
    return count;
}

pub fn solve(file_path: &str) -> u32 {
    let grid: BytesGrid = string_to_grid(read_or_panic(file_path).trim());
    assert_eq!(&grid.len(), &grid.first().expect("Expected at least one stem in grid").len()); // Assert grid is a square
    // *grid
    //     .get(coords.y)
    //     .and_then(|r| 
    //         r.get(coords.x))
    //     .expect("Reached for a point out of bounds");

    return count_squares(grid);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example1() {
        assert_eq!(1, solve("./src/y2026/d3/p1/inputs/example1.txt"));
    }

    #[test]
    fn example2() {
        assert_eq!(1, solve("./src/y2026/d3/p1/inputs/example2.txt"));
    }

    #[test]
    fn example3() {
        assert_eq!(1, solve("./src/y2026/d3/p1/inputs/example3.txt"));
    }

    #[test]
    fn example4() {
        assert_eq!(1, solve("./src/y2026/d3/p1/inputs/example4.txt"));
    }

    #[test]
    fn example5() {
        assert_eq!(2, solve("./src/y2026/d3/p1/inputs/example5.txt"));
    }
    //
    #[test]
    fn example6() {
        assert_eq!(2, solve("./src/y2026/d3/p1/inputs/example6.txt"));
    }

    #[test]
    fn example7() {
        assert_eq!(2, solve("./src/y2026/d3/p1/inputs/example7.txt"));
    }

    #[test]
    fn example8() {
        assert_eq!(2, solve("./src/y2026/d3/p1/inputs/example8.txt"));
    }

    #[test]
    fn example9() {
        assert_eq!(5, solve("./src/y2026/d3/p1/inputs/example9.txt"));
    }

    #[test]
    fn example10() {
        assert_eq!(30, solve("./src/y2026/d3/p1/inputs/example10.txt"));
    }
}
