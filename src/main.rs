mod utils;
mod day01;
mod day02;
mod day03;
mod day04;

const SEPARATOR: &'static str = "------------------";

fn main() {
    println!("Day 1\n{SEPARATOR}");
    day01::solve();
    println!("{SEPARATOR}");
    println!("Day 2\n{SEPARATOR}");
    day02::solve();
    println!("{SEPARATOR}");
    println!("Day 3\n{SEPARATOR}");
    day03::solve();
    println!("{SEPARATOR}");
    println!("Day 4\n{SEPARATOR}");
    day04::solve();
}
