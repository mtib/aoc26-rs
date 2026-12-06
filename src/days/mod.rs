use crate::common::DaySolution;

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;

pub fn get_days() -> Vec<Box<dyn DaySolution>> {
    vec![
        Box::new(day01::Day {}),
        Box::new(day02::Day::new()),
        Box::new(day03::Day {}),
        Box::new(day04::Day {}),
        Box::new(day05::Day {}),
        Box::new(day06::Day {}),
    ]
}
