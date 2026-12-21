use crate::read_or_panic;

const WAYPOINTS: &str = "roygbv";

fn solve_p1_by_looping(file_path: &str) -> u32 {
    let alg_string = read_or_panic(file_path);
    let mut alg = alg_string.trim().chars();
    let mut waypoints = WAYPOINTS.chars().cycle();

    // ignore first step
    let mut waypoint = waypoints.next().unwrap_or_else(|| panic!("waypoints cycle has returned a None"));
    let mut steps: u32 = 0;
    while let Some(next) = alg.next() {
        loop { // do-while
            steps += 1;
            waypoint = waypoints.next().unwrap_or_else(|| panic!("waypoints cycle has returned a None"));
            if waypoint == next {
                break;
            }
        }
    }

    return steps;
}

// fn solve_p1_by_mapping() {}

pub fn p1() {
    // Given algorithm key, find steps taken to traverse WAYPOINTS
    //
    // Option 1: traverse normally, counting each step
    // Option 2 (?): assign each waypoint a hashmap value and count steps relative to the current
    // position or 
    println!("DAY 2 - PART 1:");
    // println!("EXAMPLE: {:?}", solve_p1_by_looping("./src/y2026/d2/example4.txt"));
    // assert_eq!(16, solve_p1_by_looping("./src/y2026/d2/example.txt"));
    println!("INPUT: {:?}", solve_p1_by_looping("./src/y2026/d2/input1.txt"));
    println!();
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example1() {
        let example1 = solve_p1_by_looping("./src/y2026/d2/example1.txt");
        println!("EXAMPLE 1: {:?}", example1);
        assert_eq!(16, example1);
    }

    #[test]
    fn example2() {
        let example2 = solve_p1_by_looping("./src/y2026/d2/example2.txt");
        println!("EXAMPLE 1: {:?}", example2);
        assert_eq!(30, example2);
    }

    #[test]
    fn example3() {
        let example3 = solve_p1_by_looping("./src/y2026/d2/example3.txt");
        println!("EXAMPLE 1: {:?}", example3);
        assert_eq!(35, example3);
    }

    #[test]
    fn example4() {
        let example4 = solve_p1_by_looping("./src/y2026/d2/example4.txt");
        println!("EXAMPLE 1: {:?}", example4);
        assert_eq!(11, example4);
    }
}
