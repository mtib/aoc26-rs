use crate::common::DaySolution;

mod day01;
mod day02;
mod day03;

pub fn get_days() -> Vec<Box<dyn DaySolution>> {
    vec![
        Box::new(day01::Day {}),
        Box::new(day02::Day::new()),
        Box::new(day03::Day {}),
    ]
}
