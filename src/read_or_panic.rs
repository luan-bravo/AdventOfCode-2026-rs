use std::fs::File;
use std::io::Read;

pub fn read_or_panic(file_path: &str) -> String {
    let mut file = File::open(file_path)
        .unwrap_or_else(|e| panic!("Failed to open file '{}': {}", file_path, e));

    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .unwrap_or_else(|e| panic!("Failed to read file '{}' to string: {}", file_path, e));

    contents
}
