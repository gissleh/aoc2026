pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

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

    let aoc = AOC::new(2026, selected_day, selected_mode);

    aoc.run(1, day01::main);
    aoc.run(2, day02::main);
    aoc.run(3, day03::main);
    aoc.run(4, day04::main);
    aoc.run(5, day05::main);
    aoc.run(6, day06::main);
    aoc.run(7, day07::main);
    aoc.run(8, day08::main);
    aoc.run(9, day09::main);
    aoc.run(10, day10::main);
    aoc.run(11, day11::main);
    aoc.run(12, day12::main);
}
