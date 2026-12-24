pub mod benchmark;
pub use benchmark::benchmark;

pub mod read_or_panic;
pub use read_or_panic::read_or_panic;

pub mod str_to_vec;
#[allow(unused_imports)]
pub use str_to_vec::str_lines_to_vec;
