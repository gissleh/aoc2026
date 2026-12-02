use crate::parser::{Parsable, Parser};
use std::cmp::Ordering;
use std::fmt::{Debug, Display, Formatter};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::time::Instant;

pub const BOTH_PARTS: u32 = 3;

pub struct WithData<R, D>(pub R, pub D);

impl<R, D> Display for WithData<R, D>
where
    R: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (+data for next part)", self.0)
    }
}

#[derive(Clone)]
struct PartResult {
    step: usize,
    variant: Option<&'static str>,
    result_str: Option<String>,
    one_ns: i64,
    many_ns: i64,
}

impl Eq for PartResult {}

impl PartialEq<Self> for PartResult {
    fn eq(&self, other: &Self) -> bool {
        self.step == other.step
    }
}

impl PartialOrd<Self> for PartResult {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PartResult {
    fn cmp(&self, other: &Self) -> Ordering {
        self.step.cmp(&other.step)
    }
}

impl PartResult {
    const STEP_NAMES: &[&'static str] = &[
        "Parse",
        "Part 1",
        "Modify",
        "Part 2",
        "-unused-",
        "Both Parts",
    ];

    fn name(&self) -> String {
        let step_name = Self::STEP_NAMES[self.step];
        match self.variant {
            Some(variant) => format!("{step_name} ({variant})"),
            None => format!("{step_name}"),
        }
    }
}

pub struct Run {
    mode: RunMode,
    results: Vec<PartResult>,
    infos: Vec<(&'static str, String)>,
}

impl Run {
    pub fn run_part<T: Display, F: Fn() -> T>(&mut self, part: u32, f: F) -> T {
        self.run_part_alt(part, "", f)
    }

    pub fn run_part_alt<T: Display, F: Fn() -> T>(
        &mut self,
        part: u32,
        variant: &'static str,
        f: F,
    ) -> T {
        let (res, one_ns, many_ns) = bench(self.mode.is_many(), f);
        self.add_result(PartResult {
            step: (part as usize * 2) - 1,
            variant: if variant.is_empty() {
                None
            } else {
                Some(variant)
            },
            result_str: Some(res.to_string()),
            one_ns,
            many_ns,
        });

        res
    }

    pub fn run_parse<'i, T, F: Fn(Parser<'i>) -> Option<T>>(
        &mut self,
        data: &'i [u8],
        f: F,
    ) -> Option<T> {
        self.run_parse_alt("", data, f)
    }

    pub fn run_parser<'i, T: Parsable<'i>>(&mut self, data: &'i [u8]) -> Option<T> {
        self.run_parse_alt("", data, |mut parser| T::parse(&mut parser))
    }

    pub fn run_parser_alt<'i, T: Parsable<'i>>(
        &mut self,
        variant: &'static str,
        data: &'i [u8],
    ) -> Option<T> {
        self.run_parse_alt(variant, data, |mut parser| T::parse(&mut parser))
    }

    pub fn run_parse_alt<'i, T, F: Fn(Parser<'i>) -> Option<T>>(
        &mut self,
        variant: &'static str,
        data: &'i [u8],
        f: F,
    ) -> Option<T> {
        let (res, one_ns, many_ns) = bench(self.mode.is_many(), || f(Parser::new(&data)));
        let result = PartResult {
            step: 0,
            variant: if variant.is_empty() {
                None
            } else {
                Some(variant)
            },
            result_str: None,
            one_ns,
            many_ns,
        };
        self.add_result(result);

        res
    }

    pub fn run_parse_raw<T, F: Fn(&[u8]) -> Option<T>>(&mut self, data: &[u8], f: F) -> Option<T> {
        self.run_parse_raw_alt("", data, f)
    }

    pub fn run_parse_raw_alt<T, F: Fn(&[u8]) -> Option<T>>(
        &mut self,
        variant: &'static str,
        data: &[u8],
        f: F,
    ) -> Option<T> {
        let (res, one_ns, many_ns) = bench(self.mode.is_many(), || f(data));
        let result = PartResult {
            step: 0,
            variant: if variant.is_empty() {
                None
            } else {
                Some(variant)
            },
            result_str: None,
            one_ns,
            many_ns,
        };
        self.add_result(result);

        res
    }

    pub fn run_modify<T, F: Fn() -> T>(&mut self, f: F) -> T {
        self.run_modify_alt("", f)
    }

    pub fn run_modify_alt<T, F: Fn() -> T>(&mut self, variant: &'static str, f: F) -> T {
        let (res, one_ns, many_ns) = bench(self.mode.is_many(), f);
        self.add_result(PartResult {
            step: 2,
            variant: if variant.is_empty() {
                None
            } else {
                Some(variant)
            },
            result_str: None,
            one_ns,
            many_ns,
        });
        res
    }

    fn add_result(&mut self, result: PartResult) {
        self.results.push(result);
        self.results.sort();
    }

    pub fn add_info<T: Display>(&mut self, key: &'static str, value: T) {
        self.infos.push((key, value.to_string()));
    }

    pub fn add_info_debug<T: Debug>(&mut self, key: &'static str, value: T) {
        self.infos.push((key, format!("{:?}", value)));
    }
}

pub struct AOC {
    year: u16,
    selected_day: u16,
    selected_mode: RunMode,
}

impl AOC {
    pub fn new(year: u16, selected_day: u16, selected_mode: RunMode) -> Self {
        Self {
            year,
            selected_day,
            selected_mode,
        }
    }

    pub fn run<F: Fn(&mut Run, &[u8])>(&self, day: u16, f: F) {
        if self.selected_day != 0 && self.selected_day != day {
            return;
        }

        let input = Self::load(self.year, day);
        let run = &mut Run {
            mode: self.selected_mode,
            results: Vec::with_capacity(16),
            infos: Vec::with_capacity(4),
        };
        f(run, &input);

        if self.selected_mode.is_table() {
        } else {
            println!();
            println!("--- Day {day} ----");
            println!("Results:");
            for result in run.results.iter() {
                if let Some(result_str) = &result.result_str {
                    if result_str.contains("\n") {
                        println!("  {}:", result.name());
                        for line in result_str.lines() {
                            println!("    {}", line);
                        }
                    } else {
                        println!("  {}: {}", result.name(), result_str);
                    }
                }
            }
            println!();

            if !run.infos.is_empty() {
                println!("Notes:");
                for (key, value) in run.infos.iter() {
                    if value.contains("\n") {
                        println!("  {}:", key);
                        for line in value.lines() {
                            println!("    {}", line);
                        }
                    } else {
                        println!("  {}: {}", key, value);
                    }
                }
                println!();
            }

            if self.selected_mode.is_bench() {
                println!("Times:");
                for result in run.results.iter() {
                    if self.selected_mode.is_many() {
                        println!(
                            "  {}: {} (cold: {})",
                            result.name(),
                            format_duration(result.many_ns),
                            format_duration(result.one_ns),
                        );
                    } else {
                        println!("  {}: {}", result.name(), format_duration(result.one_ns));
                    }
                }
            }
        }
    }

    fn load(year: u16, day: u16) -> Vec<u8> {
        let mut buf = Vec::with_capacity(2048);
        let file_name = format!("/tmp/advent-of-code-{year:04}-day-{day:02}-input.txt");

        match File::open(file_name.clone()) {
            Ok(mut file) => {
                file.read_to_end(&mut buf).expect("Could not read file");
                buf
            }
            Err(_) => {
                let token = option_env!("AOC_SESSION").expect("token not found");
                if token == "" {
                    panic!("Env is not set")
                }

                eprintln!("Downloading input for {year:04}-{day:02}...");

                let data = reqwest::blocking::Client::builder()
                    .build()
                    .unwrap()
                    .get(format!(
                        "https://adventofcode.com/{year:04}/day/{day}/input",
                    ))
                    .header(
                        "User-Agent",
                        "AOC Runner (github.com/gissleh/aoc2026, by dev@gisle.me)",
                    )
                    .header("Authority", "adventofcode.com")
                    .header("Cookie", format!("session={}", token))
                    .send()
                    .expect("failed to send request")
                    .error_for_status()
                    .unwrap()
                    .bytes()
                    .expect("could not read file");

                buf.extend(data.iter());

                eprintln!("Saving input as {file_name}");

                let mut file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .open(file_name)
                    .expect("Could not open file");
                file.write_all(&buf).expect("Could not write file");

                data.to_vec()
            }
        }
    }
}

fn bench<T, F>(many: bool, f: F) -> (T, i64, i64)
where
    F: Fn() -> T,
{
    let before = Instant::now();
    let mut res = f();
    let after = Instant::now();
    let dur_once = after - before;
    let mut dur_many = after - before;

    let runs;
    if many {
        runs = match dur_once.as_millis() {
            0 => 2500,
            1 => 1000,
            2..6 => 500,
            6..20 => 100,
            20..60 => 50,
            60..250 => 10,
            250..900 => 3,
            900..1250 => 2,
            _ => 1,
        };

        if runs > 1 {
            let before = Instant::now();
            for _ in 0..runs {
                res = f();
            }
            let after = Instant::now();
            dur_many = after - before;
        }
    } else {
        runs = 1;
    }

    let dur_once = dur_once.as_nanos() as i64;
    let dur_many = dur_many.as_nanos() as i64 / runs as i64;

    (res, dur_once, dur_many)
}

pub fn format_duration(ns: i64) -> String {
    if ns == i64::MAX {
        return "-".to_string();
    }

    if ns > 10_000_000_000 {
        format!("{:.1}s", (ns as f64) / (1_000_000_000f64))
    } else if ns > 1_000_000_000 {
        format!("{:.2}s", (ns as f64) / (1_000_000_000f64))
    } else if ns > 1_000_000 {
        format!("{:.2}ms", (ns as f64) / (1_000_000f64))
    } else if ns > 1_000 {
        format!("{:.2}µs", (ns as f64) / (1_000f64))
    } else if ns > 0 {
        format!("{}ns", ns)
    } else if ns == 0 {
        String::from("<1ns")
    } else {
        String::from("-")
    }
}

#[derive(Debug, Eq, PartialOrd, PartialEq, Copy, Clone)]
pub enum RunMode {
    RunOnce,
    BenchOnce,
    BenchMany,
    TableOnce,
    TableMany,
}

impl TryFrom<&str> for RunMode {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, ()> {
        match value {
            "run" => Ok(RunMode::RunOnce),
            "bench-once" => Ok(RunMode::BenchOnce),
            "bench" => Ok(RunMode::BenchMany),
            "table-once" => Ok(RunMode::TableOnce),
            "table" => Ok(RunMode::TableMany),
            _ => Err(()),
        }
    }
}

impl RunMode {
    pub fn is_bench(&self) -> bool {
        match self {
            Self::TableOnce | Self::BenchOnce | Self::BenchMany | Self::TableMany => true,
            _ => false,
        }
    }

    pub fn is_many(&self) -> bool {
        match self {
            Self::BenchMany | Self::TableMany => true,
            _ => false,
        }
    }

    pub fn is_table(&self) -> bool {
        match self {
            Self::TableOnce | Self::TableMany => true,
            _ => false,
        }
    }

    pub fn duration_str(&self, dur_once: i64, dur_many: i64) -> String {
        match self {
            RunMode::BenchMany | RunMode::TableMany => format_duration(dur_many),
            _ => format_duration(dur_once),
        }
    }
}

#[derive(Eq, PartialEq)]
pub struct BothParts<P1: Display, P2: Display>(pub P1, pub P2);

impl<P1, P2> Display for BothParts<P1, P2>
where
    P1: Display,
    P2: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}, {}", self.0, self.1)
    }
}

impl<P1, P2> Debug for BothParts<P1, P2>
where
    P1: Display + Debug,
    P2: Display + Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_map()
            .key(&"P1")
            .value(&self.0)
            .key(&"P2")
            .value(&self.1)
            .finish()
    }
}
