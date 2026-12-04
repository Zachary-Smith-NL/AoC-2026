use crate::utils::read_multiline_input;

const INPUT_PATH: &'static str = "./src/day04/input.txt";

fn get_minimum_pattern_length(barcode: &str) -> usize {
    let barcode_chars: Vec<char> = barcode.chars().collect();
    let mut minimum_pattern: String = String::new();
    for i in 0..barcode.len() {
        
    };
}

pub fn solve() {
    let barcodes: Vec<String> = read_multiline_input(INPUT_PATH);

}