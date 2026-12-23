use crate::utils::benchmark;

mod utils;
mod y2026;

fn main() {
    // DAY 1

    let iterations: u32 = 1000;

    println!("DAY 1 - PART 1");
    println!("SOLUTION: {:?}", y2026::d1::p1::solve("./src/y2026/d1/input.txt"));
    println!();
    println!("DAY 1 - PART 2");
    println!("SOLUTION: {:?}", y2026::d1::p2::solve("./src/y2026/d1/input.txt"));
    println!();

    // DAY 2
    // println!("DAY 2 - PART 1 (by looping)");
    // println!("SOLUTION: {:?}", y2026::d2::p1_by_looping::solve("./src/y2026/d2/input.txt"));
    // let t_loop = benchmark(|| y2026::d2::p1_by_looping::solve("./src/y2026/d2/input.txt"), iterations);
    // println!("looping took {:?} to run {} times",t_loop, iterations);
    // println!();
    //
    // println!("DAY 2 - PART 1 (by mapping)");
    // println!("SOLUTION: {:?}", y2026::d2::p1_by_mapping::solve("./src/y2026/d2/input.txt"));
    // let t_map = benchmark(|| y2026::d2::p1_by_mapping::solve("./src/y2026/d2/input.txt"), iterations);
    // println!("mapping took {:?} to run {} times",t_map, iterations);
    //
    // println!("mapping took {}% compared to looping",
    //     t_map.div_duration_f32(t_loop) * 100 as f32);
    // println!();
    //
    // println!("DAY 2 - PART 1 (by look-up table)");
    // println!("SOLUTION: {:?}", y2026::d2::p1_by_lookup::solve("./src/y2026/d2/input.txt"));
    // let t_lookup = benchmark(|| y2026::d2::p1_by_lookup::solve("./src/y2026/d2/input.txt"), iterations);
    // println!("lookup took {:?} to run {} times",t_map, iterations);
    //
    // println!("lookup took {}% compared to mapping",
    //     t_lookup.div_duration_f32(t_map) * 100 as f32);
    // println!("lookup took {}% compared to looping",
    //     t_lookup.div_duration_f32(t_loop) * 100 as f32);
    // println!();
    //
    // println!("DAY 2 - PART 1 (by claude)");
    // println!("SOLUTION: {:?}", y2026::d2::p1_by_claude::solve("./src/y2026/d2/input.txt"));
    // let t_claude = benchmark(|| y2026::d2::p1_by_claude::solve("./src/y2026/d2/input.txt"), iterations);
    // println!("claude took {:?} to run {} times",t_map, iterations);
    // println!("claude took {}% compared to mapping",
    //     t_claude.div_duration_f32(t_map) * 100 as f32);
    // println!("claude took {}% compared to looping",
    //     t_claude.div_duration_f32(t_loop) * 100 as f32);
    // println!();

    println!("DAY 2 - PART 1 (by fxhashmap)");
    println!("SOLUTION: {:?}", y2026::d2::p1_by_fxhashmap::solve("./src/y2026/d2/input.txt"));
    let t_fxhashmap = benchmark(|| y2026::d2::p1_by_fxhashmap::solve("./src/y2026/d2/input.txt"), iterations);
    println!("fxhashmap took {:?} to run {} times",t_fxhashmap, iterations);
    println!();
    // println!("fxhashmap took {}% compared to mapping",
    //     t_fxhashmap.div_duration_f32(t_map) * 100 as f32);
    // println!("fxhashmap took {}% compared to looping",
    //     t_fxhashmap.div_duration_f32(t_loop) * 100 as f32);
    // println!("fxhashmap took {}% compared to claude's lookup",
    //     t_fxhashmap.div_duration_f32(t_claude) * 100 as f32);

    println!("DAY 2 - PART 2");
    println!("SOLUTION: {:?}", y2026::d2::p2::solve("./src/y2026/d2/input.txt"));
    let t_fxhashmap = benchmark(|| y2026::d2::p2::solve("./src/y2026/d2/input.txt"), iterations);
    println!("fxhashmap took {:?} to run {} times",t_fxhashmap, iterations);
    println!();
}
