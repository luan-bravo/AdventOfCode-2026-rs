use crate::read_or_panic;

fn file_to_vec(path: &str) -> Vec<u32> {
    let content  = read_or_panic(path);
    return content
        .lines()
        .map(|l| l
            .trim()
            .parse::<u32>()
            .expect("Could not parse a number"))
        .collect();
}

fn count_occurences(mut vector: Vec<u32>) -> Vec<(u32, usize)> {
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

fn find_podium(mut entries: Vec<(u32, usize)>) -> ((u32, usize), (u32, usize), (u32, usize)) {
    entries.sort_by(|a, b| b.1.cmp(&a.1)); // descending by count

    // Pad with (0, 0) if there were fewer than 3 distinct keys
    while entries.len() < 3 {
        entries.push((0, 0));
    }

    (entries[0], entries[1], entries[2])
}

fn solve_p1(path: &str) -> u32 {
    // Read file and make Vec<u32> out of it
    let numbers: Vec<u32> = file_to_vec(path);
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

pub fn p1() {
    println!("DAY 1 - PART 1:");
    println!("EXAMPLE:\n{:?}", solve_p1("./src/y2026/d1/example.txt"));
    println!("INPUT:\n{:?}", solve_p1("./src/y2026/d1/input1.txt"));
    println!();
}

fn find_reverse_podium(mut entries: Vec<(u32, usize)>) -> ((u32, usize), (u32, usize), (u32, usize)) {
    entries.sort_by(|a, b| b.1.cmp(&a.1)); // descending by count

    // Pad with (0, 0) if there were fewer than 3 distinct keys
    while entries.len() < 3 {
        entries.push((0, 0));
    }

    let l: usize = entries.len();

    (entries[l - 1], entries[l - 2], entries[l - 3])
}

fn solve_p2(path: &str) -> u32 {
    // Read file and make Vec<u32> out of it
    let numbers: Vec<u32> = file_to_vec(path);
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

pub fn p2() {
    println!("DAY 1 - PART 2:");
    println!("EXAMPLE:\n{:?}", solve_p2("./src/y2026/d1/example.txt"));
    println!("INPUT:\n{:?}", solve_p2("./src/y2026/d1/input2.txt"));
    println!();
}
