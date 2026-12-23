// FxHashMap<char, occurences> ::default
// count occurences
// start checking waypoints
// check for same wp as current_wp in FHM
    // if found add 6 * occurences
    // update current_wp
// remove char from FHM
// check if FHM is empty, if so return
// let largest_distance = 5
// get what character has largest_distance compared to current_wp
    // else, largest_distance -= 1
// next (or else), add distance of waypoint of largest_distance and that same distance but `(occurences - 1) * distance`
// as the rest will of the occurences distance will be `6`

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

// fn get_waypoints_distance(alg_wp: char, current_wp: char, mapped_wp: &FxHashMap<char, usize>) -> usize {
//     let alg_wp_val = mapped_wp.get(&alg_wp)
//         .expect("Expected to find algorithm waypoints in mapped waypoints, but failed");
//     let cur_wp_val  = mapped_wp.get(&current_wp)
//         .expect("Expected to find algorithm waypoints in mapped waypoints, but failed");
//
//     let difference: i32 = *alg_wp_val as i32 - *cur_wp_val as i32;
//     // println!("diff {} = cur {} - alg {}", difference, *alg_wp_val, *cur_wp_val);
//
//     let distance: usize = match difference {
//         0 => mapped_wp.len(), // Same char, will have to go all the way around the waypoints cycle again
//         d if d > 0 => d, // Target still in within this waypoints cycle; just move ahead `d` steps
//         _ => (mapped_wp.len() as i32 + difference), // Targe not within this waypoin's cycle; cycle again to get to it
//     };
//     // println!("distance {distance}");
//
//     return distance;
// }

fn map_algorithm(algorithm: &str) -> FxHashMap<char, usize> {
    let mut mapped_alg: FxHashMap<char, usize> = FxHashMap::default();
    for c in algorithm.chars() {
        match mapped_alg.get(&c) {
            Some(i) => mapped_alg.insert(c, *i + 1),
            None => mapped_alg.insert(c, 1),
        };
    }
    return mapped_alg;
}

fn find_most_distant(current_wp: char, mapped_alg: &FxHashMap<char, usize>, mapped_wp: &FxHashMap<char, usize>) -> (char, usize) {
    let mut distance: usize = WAYPOINTS.len();

    while distance != 0 {
        let current_wp_index  = mapped_wp.get(&current_wp).expect("Expected waypoint to exist in mapped waypoints hash map.");

        // last_relative_index = (relative_i + current) % len-1
        let i: usize = (*current_wp_index + distance).rem_euclid(WAYPOINTS.len());
        let most_distant_wp: char = WAYPOINTS.chars().nth(i).expect("Failed to get nth character of WAYPOINT");

        match mapped_alg.get(&most_distant_wp) {
            Some(_n) => return (most_distant_wp, distance),
            None => {},
        };
        distance -= 1;
    };

    unreachable!("no matching waypoint found for {:?}", current_wp)
}

pub fn solve(file_path: &str) -> usize {
    let alg_string: String = read_or_panic(file_path).trim().to_owned();
    let mut mapped_alg: FxHashMap<char, usize> = map_algorithm(&alg_string);

    let mapped_wp: FxHashMap<char, usize> = map_waypoints();

    let mut current_wp: char = WAYPOINTS.chars().nth(0).expect("constant WAYPOINTS expected to have at least its first character");

    let mut max_steps: usize = 0;
    let mut optmized_alg: String = String::new();
    while !mapped_alg.is_empty() {
        let (most_distant_wp, distance): (char, usize) = find_most_distant(current_wp, &mapped_alg, &mapped_wp);

        let mut i: usize = mapped_alg.remove(&most_distant_wp).expect("Expected to find char in map");
        optmized_alg.extend(std::iter::repeat_n(most_distant_wp, i));

        // Add steps of the relative distance between where currently and the most distant waypoint
        if i >= 1 {
            max_steps = max_steps + distance;
            i -= 1;
        }
        // Add steps for the repeatin waypoints, cycling
        if i >= 1 {
            max_steps = max_steps + (i * WAYPOINTS.len());
        }
        current_wp = most_distant_wp;
    }

    return max_steps;
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example1() {
        assert_eq!(32, solve("./src/y2026/d2/p2/inputs/example1.txt"));
    }

    #[test]
    fn example2() {
        assert_eq!(33, solve("./src/y2026/d2/p2/inputs/example2.txt"));
    }

    #[test]
    fn example3() {
        assert_eq!(55, solve("./src/y2026/d2/p2/inputs/example3.txt"));
    }

    #[test]
    fn example4() {
        assert_eq!(103, solve("./src/y2026/d2/p2/inputs/example4.txt"));
    }
}
