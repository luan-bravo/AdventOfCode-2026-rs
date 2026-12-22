// by DeepSeek
#[allow(unused)]
pub fn benchmark<F, R>(mut f: F, iterations: u32) -> std::time::Duration
where
    F: FnMut() -> R,
{
    // Optional: a warm-up run to get caches and CPU frequency in a stable state
    f();

    let start = std::time::Instant::now();
    for _ in 0..iterations {
        // black_box prevents the compiler from optimizing away the entire loop
        std::hint::black_box(f());
    }
    start.elapsed() / iterations
}
