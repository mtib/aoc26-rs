use std::{cmp::Ordering, error::Error, fmt::Display, fs, time::Instant};

use crate::part::{DayScope, PartImplementation, PartScope, StringPartImplementation};
use crate::{cli::parse_env, days::get_implementations};

mod cli;
mod days;
mod part;

fn main() -> Result<(), Box<dyn Error>> {
    let all_implementations = {
        let mut all_implementations = get_implementations();
        all_implementations.sort_by(|a, b| {
            let day_cmp = a.day().cmp(&b.day());
            if day_cmp != Ordering::Equal {
                return day_cmp;
            }
            a.part().cmp(&b.part())
        });
        all_implementations.into_boxed_slice()
    };

    let settings = parse_env()?;

    let results = all_implementations
        .iter()
        .map(|implementation| {
            if !settings.contains(implementation) {
                return RunResult::Skipped;
            }

            let day = implementation.day();

            let input = match fs::read_to_string(format!("input/day{:02}.txt", day)) {
                Ok(input) => input,
                Err(_) => {
                    return RunResult::Failed {
                        reason: "missing input".to_owned(),
                    };
                }
            };

            run(implementation, &input)
        })
        .zip(&all_implementations)
        .filter(|(r, _)| !r.is_skipped());

    let results = {
        let mut collected_results: Vec<_> = Vec::with_capacity(all_implementations.len());
        for (result, implementation) in results {
            println!("{}", format_result(&result, implementation));
            collected_results.push((result, implementation));
        }
        collected_results
    };

    if results.is_empty() {
        eprintln!("no implementation matches selection");
    }

    #[cfg(not(debug_assertions))]
    if !results.is_empty() {
        let (total_micros, real_time_micros, total_iterations) = results.iter().fold(
            (0u128, 0u128, 0usize),
            |(total, real_time, iterations), (result, _)| match result {
                RunResult::Ran {
                    value: _,
                    iterations: result_iterations,
                    total_duration_micros,
                } => (
                    total + (total_duration_micros / *result_iterations as u128),
                    real_time + total_duration_micros,
                    iterations + result_iterations,
                ),
                _ => (total, real_time, iterations),
            },
        );

        println!(
            "\x1B[90m∑ {} (real time {} {}\x1B[90m)\x1B[0m",
            format_duration(total_micros),
            format_duration(real_time_micros),
            format_iterations_muted(total_iterations),
        );
    }

    Ok(())
}

#[derive(Debug)]
enum RunResult {
    Skipped,
    NotImplemented,
    Failed {
        reason: String,
    },
    Ran {
        value: String,
        iterations: usize,
        total_duration_micros: u128,
    },
}

impl RunResult {
    fn is_skipped(&self) -> bool {
        matches!(self, RunResult::Skipped)
    }
}

fn format_result(result: &RunResult, implementation: &StringPartImplementation) -> String {
    let day = implementation.day();
    let part = implementation.part();
    let prefix = format!("D{}.{}", day, part.as_num());
    let suffix = match result {
        RunResult::Skipped => "skipped".to_owned(),
        RunResult::NotImplemented => "not implemented".to_owned(),
        RunResult::Failed { reason } => format!("failed: {}", reason),
        RunResult::Ran {
            value,
            iterations,
            total_duration_micros,
        } => match iterations {
            1 => format_result_value(value),
            _ => format!(
                "{} {}/it {}",
                format_result_value(value),
                format_duration(total_duration_micros / *iterations as u128),
                format_iterations_muted(*iterations),
            ),
        },
    };
    format!("{} => {}", prefix, suffix)
}

fn format_result_value(value: impl Display) -> String {
    format!("\x1B[33;1m{}\x1B[0m", value)
}

fn format_iterations_muted(value: usize) -> String {
    format!("\x1B[90m{}it\x1B[0m", value)
}

#[cfg(debug_assertions)]
fn run(implementation: &dyn PartImplementation, input: &str) -> RunResult {
    let start_time = Instant::now();
    let result = implementation.run(input);
    let end_time = Instant::now();

    match result {
        Some(value) => RunResult::Ran {
            value,
            iterations: 1,
            total_duration_micros: end_time.duration_since(start_time).as_micros(),
        },
        None => RunResult::NotImplemented,
    }
}

#[cfg(not(debug_assertions))]
fn run(implementation: &dyn PartImplementation, input: &str) -> RunResult {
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
        result = implementation.run(input);
        let end_time = Instant::now();
        iterations += 1;
        total_duration_micros += end_time.duration_since(start_time).as_micros();
        if result.is_none() {
            break;
        }
    }
    match result {
        Some(result) => RunResult::Ran {
            value: result,
            iterations,
            total_duration_micros,
        },
        None => RunResult::NotImplemented,
    }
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
