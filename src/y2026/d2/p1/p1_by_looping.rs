use crate::utils::read_or_panic;

const WAYPOINTS: &str = "roygbv";

pub fn solve(file_path: &str) -> u32 {
    let alg_string = read_or_panic(file_path);
    let mut alg = alg_string.trim().chars();
    let mut waypoints = WAYPOINTS.chars().cycle();

    // TODO: figure out how to not ignore first step
    #[allow(unused_assignments)]
    let mut waypoint = waypoints.next().expect("waypoints cycle has returned a None");
    let mut steps: u32 = 0;
    while let Some(next) = alg.next() {
        loop { // do-while
            steps += 1;
            waypoint = waypoints.next().expect("waypoints cycle has returned a None");
            if waypoint == next {
                break;
            }
        }
    }

    return steps;
}

#[cfg(test)]
mod test {
    use super::*;

    // Part 1 by looping
    #[test]
    fn p1_example1_looping() {
        assert_eq!(16, solve("./src/y2026/d2/p1/inputs/example1.txt"));
    }

    #[test]
    fn p1_example2_looping() {
        assert_eq!(11, solve("./src/y2026/d2/p1/inputs/example2.txt"));
    }

    #[test]
    fn p1_example3_looping() {
        assert_eq!(30, solve("./src/y2026/d2/p1/inputs/example3.txt"));
    }

    #[test]
    fn p1_example4_looping() {
        assert_eq!(35, solve("./src/y2026/d2/p1/inputs/example4.txt"));
    }
}
