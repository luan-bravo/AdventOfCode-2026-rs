use crate::utils::read_or_panic;

pub fn file_to_vec(path: &str) -> Vec<u32> {
    let content  = read_or_panic(path);
    return content
        .lines()
        .map(|l| l
            .trim()
            .parse::<u32>()
            .expect("Could not parse a number"))
        .collect();
}

pub fn count_occurences(mut vector: Vec<u32>) -> Vec<(u32, usize)> {
    vector.sort_unstable();

    let mut counts: Vec<(u32, usize)> = Vec::new();
    for x in vector {
        match counts.last_mut() {
            Some((last, n)) if *last == x => *n += 1,
            _ => counts.push((x, 1)),
        }
    }
    counts
}
