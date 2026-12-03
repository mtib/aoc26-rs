use std::{env, fs, time::Instant};

use crate::{
    common::{DaySolution, PARTS, Part, PartSetting},
    days::get_days,
};

pub mod common;
mod days;

fn main() {
    let args: Vec<String> = env::args().collect();
    let days = get_days();
    let day_num: u8 = args.get(1).map(|d| d.parse().unwrap()).unwrap_or(
        days.iter()
            .max_by_key(|d| d.to_number())
            .unwrap()
            .to_number(),
    );

    let part_setting = args
        .get(2)
        .map(|p| {
            PartSetting::Part(match p.as_str() {
                "1" => Part::First,
                "2" => Part::Second,
                _ => panic!("Invalid part arg"),
            })
        })
        .unwrap_or_default();

    let day_impl = days
        .iter()
        .find(|d| d.to_number() == day_num)
        .expect("Day not implemented");

    let input = match fs::read_to_string(format!("input/day{:02}.txt", day_num)) {
        Ok(input) => input,
        _ => {
            println!("input missing");
            return;
        }
    };

    for part in PARTS {
        if !(part_setting.runs_part(&part)) {
            continue;
        }
        let result = run(day_impl.as_ref(), &part, &input);
        println!("{}", format_result(result, day_num, &part))
    }
}

struct RunResult {
    value: i64,
    iterations: usize,
    total_duration_micros: u128,
}

impl RunResult {
    fn format(&self, day_num: u8, part: &Part) -> String {
        match self.iterations {
            1 => format!("day {} part {} => {}", day_num, part.to_num(), self.value),
            _ => format!(
                "day {} part {} => {} in {}",
                day_num,
                part.to_num(),
                self.value,
                format_duration(self.total_duration_micros / self.iterations as u128)
            ),
        }
    }
}

fn format_result(result: Option<RunResult>, day_num: u8, part: &Part) -> String {
    match result {
        Some(r) => r.format(day_num, part),
        None => format!("day {} part {} not implemented", day_num, part.to_num()),
    }
}

#[cfg(debug_assertions)]
fn run(day_impl: &dyn DaySolution, part: &Part, input: &str) -> Option<RunResult> {
    let start_time = Instant::now();
    let result = match part {
        Part::First => day_impl.run_first(&input),
        Part::Second => day_impl.run_second(&input),
    }?;
    let end_time = Instant::now();
    Some(RunResult {
        value: result,
        iterations: 1,
        total_duration_micros: end_time.duration_since(start_time).as_micros(),
    })
}

#[cfg(not(debug_assertions))]
fn run(day_impl: &dyn DaySolution, part: &Part, input: &str) -> Option<RunResult> {
    let global_start = Instant::now();
    let mut iterations = 0;
    let mut total_duration_micros = 0;
    let mut result = None;
    while iterations < 1000 && global_start.elapsed().as_secs() < 10 {
        let start_time = Instant::now();
        result = Some(match part {
            Part::First => day_impl.run_first(&input),
            Part::Second => day_impl.run_second(&input),
        }?);
        let end_time = Instant::now();
        iterations += 1;
        total_duration_micros += end_time.duration_since(start_time).as_micros()
    }
    Some(RunResult {
        value: result?,
        iterations,
        total_duration_micros,
    })
}

fn format_duration(elapsed_micros: u128) -> String {
    if elapsed_micros < 1_000 {
        format!("{} µs", elapsed_micros)
    } else if elapsed_micros < 1_000_000 {
        format!("{} ms", elapsed_micros / 1_000)
    } else {
        format!("{} s", elapsed_micros / 1_000_000)
    }
}
