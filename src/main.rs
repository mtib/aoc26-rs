use std::{env, fmt::Display, fs, time::Instant};

use crate::days::StringDaySolution;
use crate::{
    cli::{DaySetting, PartSetting},
    days::get_days,
    part::{PARTS, Part},
};

mod cli;
pub mod day;
mod days;
mod part;

fn main() {
    let args: Vec<String> = env::args().collect();
    let days = get_days();
    let day_select = {
        let day_select = args
            .get(1)
            .map(|d| d.parse().map(DaySetting::Day))
            .unwrap_or(Ok(DaySetting::All));

        match day_select {
            Ok(d) => d,
            Err(e) => {
                println!("invalid day: {}", e);
                return;
            }
        }
    };

    let part_setting = {
        let part_setting = match day_select {
            DaySetting::All => Ok(PartSetting::Both),
            _ => args
                .get(2)
                .map(|p| PartSetting::try_from(p.as_str()))
                .unwrap_or(Ok(PartSetting::Both)),
        };
        match part_setting {
            Ok(setting) => setting,
            Err(message) => {
                println!("{}", message);
                return;
            }
        }
    };

    let days = {
        let mut days: Vec<Box<dyn StringDaySolution>> = days
            .into_iter()
            .filter(|d| day_select.contains(d.as_ref()))
            .collect();
        days.sort_by_key(|day| day.to_number());
        days.into_boxed_slice()
    };

    if days.is_empty() {
        println!("no day implementation matches your selection");
        return;
    }

    let mut results = vec![];
    for day in days {
        let day_num = day.to_number();
        let input = match fs::read_to_string(format!("input/day{:02}.txt", day_num)) {
            Ok(input) => input,
            _ => {
                println!("input missing for day {}", day_num);
                return;
            }
        };

        for part in PARTS {
            if !(part_setting.runs_part(&part)) {
                continue;
            }
            let result = run(day.as_ref(), &part, &input);
            println!("{}", format_result(&result, day_num, &part));
            if let Some(result) = result {
                results.push(result);
            }
        }
    }

    #[cfg(not(debug_assertions))]
    if results.len() > 1 {
        let (total_micros, real_time_micros, total_iterations) = results.iter().fold(
            (0u128, 0u128, 0usize),
            |(total, real_time, iterations), result| {
                (
                    total + (result.total_duration_micros / result.iterations as u128),
                    real_time + result.total_duration_micros,
                    iterations + result.iterations,
                )
            },
        );
        println!(
            "\x1B[90m∑ {} (real time {} {}\x1B[90m)\x1B[0m",
            format_duration(total_micros),
            format_duration(real_time_micros),
            format_iterations_muted(total_iterations),
        );
    }
}

#[derive(Debug)]
struct RunResult {
    value: String,
    iterations: usize,
    total_duration_micros: u128,
}

impl RunResult {
    fn format(&self, day_num: u8, part: &Part) -> String {
        match self.iterations {
            1 => format!(
                "D{}.{} => {}",
                day_num,
                part.to_num(),
                format_result_value(&self.value)
            ),
            _ => format!(
                "D{}.{} => {} {}/it {}",
                day_num,
                part.to_num(),
                format_result_value(&self.value),
                format_duration(self.total_duration_micros / self.iterations as u128),
                format_iterations_muted(self.iterations),
            ),
        }
    }
}

impl std::fmt::Display for RunResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&format_result_value(&self.value))
    }
}

fn format_result(result: &Option<RunResult>, day_num: u8, part: &Part) -> String {
    match result {
        Some(r) => r.format(day_num, part),
        None => format!("day {} part {} not implemented", day_num, part.to_num()),
    }
}

fn format_result_value(value: impl Display) -> String {
    format!("\x1B[33;1m{}\x1B[0m", value)
}

fn format_iterations_muted(value: usize) -> String {
    format!("\x1B[90m{}it\x1B[0m", value)
}

#[cfg(debug_assertions)]
fn run(day_impl: &dyn StringDaySolution, part: &Part, input: &str) -> Option<RunResult> {
    let start_time = Instant::now();
    let result = match part {
        Part::First => day_impl.run_first(input),
        Part::Second => day_impl.run_second(input),
    }?;
    let end_time = Instant::now();
    Some(RunResult {
        value: result,
        iterations: 1,
        total_duration_micros: end_time.duration_since(start_time).as_micros(),
    })
}

#[cfg(not(debug_assertions))]
fn run(day_impl: &dyn StringDaySolution, part: &Part, input: &str) -> Option<RunResult> {
    let global_start = Instant::now();
    let mut iterations = 0;
    let mut total_duration_micros = 0;
    let mut result = None;
    loop {
        let global_seconds_elapsed = global_start.elapsed().as_secs();
        if iterations >= 1000 || global_seconds_elapsed > 1 && iterations >= 10 {
            break;
        }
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
        format!("{}µs", elapsed_micros)
    } else if elapsed_micros < 1_000_000 {
        format!("{}ms", elapsed_micros / 1_000)
    } else {
        format!("{}s", elapsed_micros / 1_000_000)
    }
}
