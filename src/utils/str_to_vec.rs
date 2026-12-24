pub fn str_lines_to_vec<T>(s: &str) -> Vec<T> 
where
    T: std::str::FromStr,
    T::Err: std::fmt::Debug,
{
    s
        .lines()
        .map(|l| l
            .trim()
            .parse::<T>()
            .expect("Failed to parse an item into a vector"))
        .collect()
}

pub fn str_to_bytes_vec(s: &str) -> Vec<u8> {
    s
        .as_bytes()
        .to_vec()
}
