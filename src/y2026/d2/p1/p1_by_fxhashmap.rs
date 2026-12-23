use crate::utils::read_or_panic;
use rustc_hash::FxHashMap;

const WAYPOINTS: &str = "roygbv";

fn map_waypoints() -> FxHashMap<char, usize> {
    let mut mapped_waypoints: FxHashMap<char, usize> = FxHashMap::default();
    for (i, wp) in WAYPOINTS.chars().enumerate() {
        mapped_waypoints.insert(wp, i);
    }
    return mapped_waypoints;
}

fn get_waypoints_distance(alg_wp: char, current_wp: char, mapped_wp: &FxHashMap<char, usize>) -> usize {
    let alg_wp_val = mapped_wp.get(&alg_wp)
        .expect("Expected to find algorithm waypoints in mapped waypoints, but failed");
    let cur_wp_val  = mapped_wp.get(&current_wp)
        .expect("Expected to find algorithm waypoints in mapped waypoints, but failed");

    let difference: isize = *alg_wp_val as isize - *cur_wp_val as isize;
    // println!("diff {} = cur {} - alg {}", difference, *alg_wp_val, *cur_wp_val);

    let distance: usize = match difference {
        0 => mapped_wp.len(), // Same char, will have to go all the way around the waypoints cycle again
        d if d > 0 => d as usize, // Target still in within this waypoints cycle; just move ahead `d` steps
        _ => (mapped_wp.len() as isize + difference) as usize, // Targe not within this waypoin's cycle; cycle again to get to it
    };
    // println!("distance {distance}");

    return distance;
}

pub fn solve(file_path: &str) -> usize {
    let mut steps: usize = 0;

    let file_string: String = read_or_panic(file_path);
    let trimmed: &str = file_string.trim();

    let mapped_waypoints: FxHashMap<char, usize> = map_waypoints();

    // println!("Mapped_waypoints: {:?}", mapped_waypoints);
    // println!("Mapped_waypoints len: {:?}", mapped_waypoints.len());
    // println!("Distance v and b (5): {}", get_waypoints_distance('v', 'b', &mapped_waypoints));

    // let mut waypoints = WAYPOINTS.chars().cycle();
    // let mut waypoint = waypoints.next().expect("waypoints cycle has returned a None");

    let mut current_wp: char = WAYPOINTS.chars().nth(0)
        .expect("constant WAYPOINTS expected to have at least its first character");
    let mut alg = trimmed.chars();

    while let Some(next) = alg.next() {
        steps += get_waypoints_distance(next, current_wp, &mapped_waypoints);
        current_wp = next;
    }

    return steps;
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1_example1_fxhashmap() {
        assert_eq!(16, solve("./src/y2026/d2/p1/inputs/example1.txt"));
    }

    #[test]
    fn p1_example2_fxhashmap() {
        assert_eq!(11, solve("./src/y2026/d2/p1/inputs/example2.txt"));
    }

    #[test]
    fn p1_example3_fxhashmap() {
        assert_eq!(30, solve("./src/y2026/d2/p1/inputs/example3.txt"));
    }

    #[test]
    fn p1_example4_fxhashmap() {
        assert_eq!(35, solve("./src/y2026/d2/p1/inputs/example4.txt"));
    }
}
