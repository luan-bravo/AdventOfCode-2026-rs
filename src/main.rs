use crate::utils::benchmark;

mod utils;
mod y2026;

fn main() {
    // DAY 1
    println!("DAY 1 - PART 1");
    println!("SOLUTION: {:?}\n", y2026::d1::p1::solve("./src/y2026/d1/input.txt"));
    println!("DAY 1 - PART 2");
    println!("SOLUTION: {:?}\n", y2026::d1::p2::solve("./src/y2026/d1/input.txt"));

    // DAY 2
    println!("DAY 2 - PART 1 (by looping)");
    println!("SOLUTION: {:?}\n", y2026::d2::p1_by_looping::solve("./src/y2026/d2/input.txt"));
    println!("DAY 2 - PART 1 (by mapping)");
    println!("SOLUTION: {:?}\n", y2026::d2::p1_by_mapping::solve("./src/y2026/d2/input.txt"));

    let iterations = 10000;
    let t_loop = benchmark(|| y2026::d2::p1_by_looping::solve("./src/y2026/d2/input.txt"), iterations);
    let t_map = benchmark(|| y2026::d2::p1_by_mapping::solve("./src/y2026/d2/input.txt"), iterations);
    let ratio = t_map.div_duration_f32(t_loop);

    println!("mapping took {}% compared to looping", ratio * 100 as f32)

    // y2026::d2::p2();
}
