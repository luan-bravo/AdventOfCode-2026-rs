use super::common::*;

fn find_podium(mut entries: Vec<(u32, usize)>) -> ((u32, usize), (u32, usize), (u32, usize)) {
    entries.sort_by(|a, b| b.1.cmp(&a.1)); // descending by count

    // Pad with (0, 0) if there were fewer than 3 distinct keys
    while entries.len() < 3 {
        entries.push((0, 0));
    }

    (entries[0], entries[1], entries[2])
}

pub fn solve(file_path: &str) -> u32 {
    // Read file and make Vec<u32> out of it
    let numbers: Vec<u32> = file_to_vec(file_path);
    // println!("INTO VECTOR:\n{:?}", numbers); // GOOD

    // Count how many times each appears in the list
    let num_occurences: Vec<(u32, usize)> = count_occurences(numbers);
    // println!("MAP:\n{:?}", num_occurences);

    // Find podium
    let podium: ((u32, usize), (u32, usize), (u32, usize)) = find_podium(num_occurences);
    // println!("PODIUM:\n{:?}", podium);

    // Multiply podium keys
    return podium.0.0 * podium.1.0 * podium.2.0;
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(186276, solve("./src/y2026/d1/example.txt"));
    }
}
