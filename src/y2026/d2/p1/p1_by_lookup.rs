use crate::utils::read_or_panic;

// use std::sync::OnceLock;

const WAYPOINTS: &str = "roygbv";

const LOOKUP_LEN: usize = 256;

const fn build_ascii_lookup() -> [usize; LOOKUP_LEN] {
    let mut table: [usize; LOOKUP_LEN] = [usize::MAX; LOOKUP_LEN];
    let bytes = WAYPOINTS.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        table[bytes[i] as usize] = i;
        i += 1;
    }
    table
}

const LOOKUP: [usize; LOOKUP_LEN] = build_ascii_lookup();
// LOOKUP['r' as usize] = 0
// LOOKUP['o' as usize] = 1
// ...

fn get_waypoints_distance(alg_wp: char, current_wp: char, n: usize) -> usize {
    let alg_val = LOOKUP[alg_wp as usize];
    let cur_val = LOOKUP[current_wp as usize];

    debug_assert!(alg_val != usize::MAX, "unknown waypoint: {alg_wp}");
    debug_assert!(cur_val != usize::MAX, "unknown waypoint: {current_wp}");

    let difference = alg_val as isize - cur_val as isize;

    match difference {
        0 => n,
        d if d > 0 => d as usize,
        _ => (n as isize + difference) as usize,
    }
}

pub fn solve(file_path: &str) -> usize {
    let file_string = read_or_panic(file_path);
    let trimmed = file_string.trim();

    let n = WAYPOINTS.len();
    let mut steps: usize = 0;

    let mut current_wp = WAYPOINTS.chars().next()
        .expect("WAYPOINTS must be non-empty");

    for next in trimmed.chars() {
        steps += get_waypoints_distance(next, current_wp, n);
        current_wp = next;
    }

    steps
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1_example1_lookup() {
        assert_eq!(16, solve("./src/y2026/d2/p1/inputs/example1.txt"));
    }

    #[test]
    fn p1_example2_lookup() {
        assert_eq!(11, solve("./src/y2026/d2/p1/inputs/example2.txt"));
    }

    #[test]
    fn p1_example3_lookup() {
        assert_eq!(30, solve("./src/y2026/d2/p1/inputs/example3.txt"));
    }

    #[test]
    fn p1_example4_lookup() {
        assert_eq!(35, solve("./src/y2026/d2/p1/inputs/example4.txt"));
    }
}
