use crate::utils::read_or_panic;

fn index(wp: u8) -> usize {
    match wp {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("unknown waypoint: {}", wp as char),
    }
}

pub fn solve(file_path: &str) -> usize {
    let input: String = read_or_panic(file_path);
    let mut current: usize = 0; // 'r'
    let mut steps: usize = 0;

    for wp in input.trim().bytes() {
        let target: usize = index(wp);
        // result is in 1..=6, so the same waypoint costs a full lap
        steps += (target + 5 - current) % 6 + 1;
        current = target;
    }

    steps
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1_example1_claude() {
        assert_eq!(16, solve("./src/y2026/d2/p1/inputs/example1.txt"));
    }

    #[test]
    fn p1_example2_claude() {
        assert_eq!(11, solve("./src/y2026/d2/p1/inputs/example2.txt"));
    }

    #[test]
    fn p1_example3_claude() {
        assert_eq!(30, solve("./src/y2026/d2/p1/inputs/example3.txt"));
    }

    #[test]
    fn p1_example4_claude() {
        assert_eq!(35, solve("./src/y2026/d2/p1/inputs/example4.txt"));
    }
}
