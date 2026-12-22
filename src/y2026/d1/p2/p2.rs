use super::common::*;

fn find_reverse_podium(mut entries: Vec<(u32, usize)>) -> ((u32, usize), (u32, usize), (u32, usize)) {
    entries.sort_by(|a, b| b.1.cmp(&a.1)); // descending by count

    // Pad with (0, 0) if there were fewer than 3 distinct keys
    while entries.len() < 3 {
        entries.push((0, 0));
    }

    let l: usize = entries.len();

    (entries[l - 1], entries[l - 2], entries[l - 3])
}

pub fn solve(file_path: &str) -> u32 {
    // Read file and make Vec<u32> out of it
    let numbers: Vec<u32> = file_to_vec(file_path);
    // println!("INTO VECTOR:\n{:?}", numbers); // GOOD

    // Count how many times each appears in the list
    let num_occurences: Vec<(u32, usize)> = count_occurences(numbers);
    // println!("MAP:\n{:?}", num_occurences);

    // Find podium
    let reverse_podium: ((u32, usize), (u32, usize), (u32, usize)) = find_reverse_podium(num_occurences);
    // println!("reverse_podium:\n{:?}", reverse_podium);

    // Multiply reverse_podium keys
    return reverse_podium.0.0 * reverse_podium.1.0 * reverse_podium.2.0;
}


#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(193050, solve("./src/y2026/d1/example.txt"));
    }
}
