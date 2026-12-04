use std::fs::read_to_string;

pub fn read_multiline_input(filepath: &str) -> Vec<String> {
    let mut raw_input: Vec<String> = Vec::new();
    for line in read_to_string(filepath).unwrap().lines() {
        raw_input.push(line.to_string());
    }

    raw_input
}