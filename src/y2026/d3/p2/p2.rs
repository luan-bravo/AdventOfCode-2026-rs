use super::common::*;
use crate::utils::read_or_panic;

fn count_squares(grid: Grid) -> u32 {
    let len = grid.len();
    let mut count: u32 = 0;
    // let mut _found_coords: Vec<[Coords; 4]> = Vec::new();
    // `len - 1 - 1 ` because no squares can form at the last row/column of the grid
    '_y: for y in 0..len - 1 {
        'x: for x in 0..len - 1 {
            'square_size: for square_size in 2..=len {
                'rotation_offset: for rotation_offset in 0..=square_size - 2 {
                    //dbg!();
                    //dbg!((y, x, square_size, rotation_offset));

                    let top_left = Coords { x, y };
                    //dbg!(&top_left);

                    let tl_cell = get_cell(&grid, &top_left);
                    //dbg!(tl_cell);
                    if tl_cell != VERTEX {
                        continue 'x;
                    }

                    // check if rotation made bottom_left out of bounds without panicking
                    let bl_x: isize = (x as isize) - (rotation_offset as isize);
                    //dbg!(bl_x);
                    if bl_x < 0 {
                        continue 'square_size;
                    }
                    let bottom_left = Coords {
                        x: bl_x as usize,
                        y: y + square_size - 1 - rotation_offset,
                    };
                    //dbg!(&bottom_left);
                    if bottom_left.x > len - 1 || bottom_left.y > len - 1 {
                        continue 'rotation_offset;
                    };

                    let bl_cell = get_cell(&grid, &bottom_left);
                    //dbg!(bl_cell);
                    if bl_cell != VERTEX {
                        continue 'rotation_offset;
                    }

                    let top_right = Coords {
                        x: x + square_size - 1 - rotation_offset,
                        y: y + rotation_offset,
                    };
                    //dbg!(&top_right);
                    if top_right.x > len - 1 || top_right.y > len - 1 {
                        continue 'rotation_offset;
                    };

                    let tr_cell = get_cell(&grid, &top_right);
                    //dbg!(tr_cell);
                    if tr_cell != VERTEX {
                        continue 'rotation_offset;
                    }

                    let bottom_right = Coords {
                        x: top_right.x - rotation_offset,
                        y: y + square_size - 1,
                    };
                    //dbg!(&bottom_right);
                    if bottom_right.x > len - 1 || bottom_right.y > len - 1 {
                        continue 'rotation_offset;
                    };

                    let br_cell = get_cell(&grid, &bottom_right);
                    //dbg!(br_cell);
                    if br_cell != VERTEX {
                        continue 'rotation_offset;
                    }


                    // eprintln!("------------------- FOUND -------------------");
                    // found_coords.push(//dbg!([top_left, top_right, bottom_left, bottom_right]));

                    count += 1;
                    //dbg!(count);
                }
            }
        }
    }
    //dbg!(found_coords);
    return count;
}

pub fn solve(file_path: &str) -> u32 {
    let grid: Grid = string_to_grid(read_or_panic(file_path).trim());
    // Assert grid is a square
    assert_eq!(
        &grid.len(),
        &grid
            .first()
            .expect("Expected at least one stem in grid")
            .len()
    );

    return count_squares(grid);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn my_example1() {
        assert_eq!(2, solve("./src/y2026/d3/p2/inputs/my_example1.txt"));
    }

    #[test]
    fn my_example2() {
        assert_eq!(6, solve("./src/y2026/d3/p2/inputs/my_example2.txt"));
    }

    #[test]
    fn example1() {
        assert_eq!(1, solve("./src/y2026/d3/p2/inputs/example1.txt"));
    }

    #[test]
    fn example2() {
        assert_eq!(1, solve("./src/y2026/d3/p2/inputs/example2.txt"));
    }

    #[test]
    fn example3() {
        assert_eq!(1, solve("./src/y2026/d3/p2/inputs/example3.txt"));
    }

    #[test]
    fn example4() {
        assert_eq!(1, solve("./src/y2026/d3/p2/inputs/example4.txt"));
    }

    #[test]
    fn example5() {
        assert_eq!(6, solve("./src/y2026/d3/p2/inputs/example5.txt"));
    }

    #[test]
    fn example6() {
        assert_eq!(6, solve("./src/y2026/d3/p2/inputs/example6.txt"));
    }

    #[test]
    fn example7() {
        assert_eq!(5, solve("./src/y2026/d3/p2/inputs/example7.txt"));
    }

    #[test]
    fn example8() {
        assert_eq!(196, solve("./src/y2026/d3/p2/inputs/example8.txt"));
    }
}
