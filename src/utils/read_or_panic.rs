use std::fs::File;
use std::io::Read;

pub fn read_or_panic(file_path: &str) -> String {
    let mut file = File::open(file_path).expect("Failed to open file");

    let mut contents = String::new();
    file.read_to_string(&mut contents).expect("Failed to read file to string");

    contents
}
