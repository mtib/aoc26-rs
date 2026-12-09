use std::fmt::Display;

use crate::part::{PartImplementation, StringPartImplementation, TypedPartImplementation};

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;

#[allow(dead_code)]
fn make_typed<T: Display + 'static>(
    day: u8,
    part: u8,
    implementation: impl Fn(&str) -> Option<T> + 'static,
) -> Box<dyn PartImplementation> {
    TypedPartImplementation::new(day, part.try_into().unwrap(), implementation).boxed()
}

fn make_option<T: Display + 'static>(
    day: u8,
    part: u8,
    implementation: impl Fn(&str) -> Option<T> + 'static,
) -> StringPartImplementation {
    StringPartImplementation::new_from_option(day, part.try_into().unwrap(), implementation)
}

fn make_value<T: Display + 'static>(
    day: u8,
    part: u8,
    implementation: impl Fn(&str) -> T + 'static,
) -> StringPartImplementation {
    StringPartImplementation::new_from_value(day, part.try_into().unwrap(), implementation)
}

pub fn get_implementations() -> Vec<StringPartImplementation> {
    vec![
        make_option(1, 1, day01::part_1),
        make_option(1, 2, day01::part_2),
        make_option(2, 1, day02::part_1),
        make_option(2, 2, day02::part_2),
        make_option(3, 1, day03::part_1),
        make_option(3, 2, day03::part_2),
        make_option(4, 1, day04::part_1),
        make_option(4, 2, day04::part_2),
        make_option(5, 1, day05::part_1),
        make_option(5, 2, day05::part_2),
        make_option(6, 1, day06::part_1),
        make_option(6, 2, day06::part_2),
        make_value(7, 1, day07::part_1),
        make_value(7, 2, day07::part_2),
        make_value(8, 1, day08::part_1),
        make_value(8, 2, day08::part_2),
        make_value(9, 1, day09::part_1),
    ]
}
