use crate::utils::benchmark;

mod utils;
mod y2026;

fn main() {
    // DAY 1

    let iterations: u32 = 2000;

    println!("DAY 1 - PART 1");
    println!("SOLUTION: {:?}", y2026::d1::p1::solve("./src/y2026/d1/input.txt"));
    println!();
    println!("DAY 1 - PART 2");
    println!("SOLUTION: {:?}", y2026::d1::p2::solve("./src/y2026/d1/input.txt"));
    println!();

    // DAY 2
    // println!("DAY 2 - PART 1 (by looping)");
    // println!("SOLUTION: {:?}", y2026::d2::p1_by_looping::solve("./src/y2026/d2/input.txt"));
    // let t_d2p1_loop = benchmark(|| y2026::d2::p1_by_looping::solve("./src/y2026/d2/input.txt"), iterations);
    // println!("looping took {:?}", t_d2p1_loop);
    // println!();
    //
    // println!("DAY 2 - PART 1 (by mapping)");
    // println!("SOLUTION: {:?}", y2026::d2::p1_by_mapping::solve("./src/y2026/d2/input.txt"));
    // let t_d2p1_map = benchmark(|| y2026::d2::p1_by_mapping::solve("./src/y2026/d2/input.txt"), iterations);
    // println!("mapping took {:?}", t_d2p1_map);
    //
    // println!("mapping took {}% compared to looping",
    //     t_d2p1_map.div_duration_f32(t_d2p1_loop) * 100 as f32);
    // println!();
    //
    // println!("DAY 2 - PART 1 (by look-up table)");
    // println!("SOLUTION: {:?}", y2026::d2::p1_by_lookup::solve("./src/y2026/d2/input.txt"));
    // let t_d2p1_lookup = benchmark(|| y2026::d2::p1_by_lookup::solve("./src/y2026/d2/input.txt"), iterations);
    // println!("lookup took {:?}", t_d2p1_map);
    //
    // println!("lookup took {}% compared to mapping",
    //     t_d2p1_lookup.div_duration_f32(t_d2p1_map) * 100 as f32);
    // println!("lookup took {}% compared to looping",
    //     t_d2p1_lookup.div_duration_f32(t_d2p1_loop) * 100 as f32);
    // println!();
    //
    // println!("DAY 2 - PART 1 (by claude)");
    // println!("SOLUTION: {:?}", y2026::d2::p1_by_claude::solve("./src/y2026/d2/input.txt"));
    // let t_d2p1_claude = benchmark(|| y2026::d2::p1_by_claude::solve("./src/y2026/d2/input.txt"), iterations);
    // println!("claude took {:?}", t_d2p1_map);
    // println!("claude took {}% compared to mapping",
    //     t_d2p1_claude.div_duration_f32(t_d2p1_map) * 100 as f32);
    // println!("claude took {}% compared to looping",
    //     t_d2p1_claude.div_duration_f32(t_d2p1_loop) * 100 as f32);
    // println!();

    println!("DAY 2 - PART 1 (by fxhashmap)");
    println!("SOLUTION: {:?}", y2026::d2::p1_by_fxhashmap::solve("./src/y2026/d2/input.txt"));
    let t_d2p1_fxhashmap = benchmark(|| y2026::d2::p1_by_fxhashmap::solve("./src/y2026/d2/input.txt"), iterations);
    println!("fxhashmap took {:?}", t_d2p1_fxhashmap);
    println!();
    // println!("fxhashmap took {}% compared to mapping",
    //     t_d2p1_fxhashmap.div_duration_f32(t_d2p1_map) * 100 as f32);
    // println!("fxhashmap took {}% compared to looping",
    //     t_d2p1_fxhashmap.div_duration_f32(t_d2p1_loop) * 100 as f32);
    // println!("fxhashmap took {}% compared to claude's lookup",
    //     t_d2p1_fxhashmap.div_duration_f32(t_d2p1_claude) * 100 as f32);

    println!("DAY 2 - PART 2");
    println!("SOLUTION: {:?}", y2026::d2::p2::solve("./src/y2026/d2/input.txt"));
    let t_d2p2 = benchmark(|| y2026::d2::p2::solve("./src/y2026/d2/input.txt"), iterations);
    println!("d2p2 took {:?}", t_d2p2);
    println!();

    println!("DAY 3 - PART 1");
    println!("SOLUTION: {:?}", y2026::d3::p1::solve("./src/y2026/d3/input.txt"));
    let t_d3p1 = benchmark(|| y2026::d3::p1::solve("./src/y2026/d3/input.txt"), iterations);
    println!("d3p1 took {:?}", t_d3p1);
    println!();

    println!("DAY 3 - PART 2");
    println!("SOLUTION: {:?}", y2026::d3::p2::solve("./src/y2026/d3/input.txt"));
    let t_d3p2 = benchmark(|| y2026::d3::p2::solve("./src/y2026/d3/input.txt"), iterations);
    println!("d3p2 took {:?}", t_d3p2);
    println!();
}
