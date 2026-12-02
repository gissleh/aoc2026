pub mod day12;
pub mod day13;
pub mod day23;

use chrono::Datelike;
use common::aoc::{AOC, RunMode};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let selected_mode = args
        .get(1)
        .map(|v| RunMode::try_from(v.as_str()))
        .or(Some(Ok(RunMode::RunOnce)))
        .expect("No run mode specified")
        .expect("Invalid run mode");
    let selected_day = args
        .get(2)
        .map(|v| v.parse::<u32>().unwrap())
        .or(Some(chrono::Local::now().day()))
        .expect("Day number not provided") as u16;

    let aoc = AOC::new(2021, selected_day, selected_mode);

    aoc.run(12, day12::main);
    aoc.run(13, day13::main);
    aoc.run(23, day23::main);
}
