pub mod day24;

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

    let aoc = AOC::new(2023, selected_day, selected_mode);

    aoc.run(24, day24::main);
}
