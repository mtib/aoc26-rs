use crate::day::{DayNumbered, DaySolution};

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;

pub trait StringDaySolution {
    fn to_number(&self) -> u8;
    fn run_first(&self, input: &str) -> Option<String>;
    fn run_second(&self, input: &str) -> Option<String>;
}

impl<D> StringDaySolution for D
where
    D: DaySolution,
{
    fn to_number(&self) -> u8 {
        DayNumbered::to_number(self)
    }

    fn run_first(&self, input: &str) -> Option<String> {
        DaySolution::run_first(self, input).map(|out| format!("{}", out))
    }

    fn run_second(&self, input: &str) -> Option<String> {
        DaySolution::run_second(self, input).map(|out| format!("{}", out))
    }
}

impl DayNumbered for dyn StringDaySolution {
    fn to_number(&self) -> u8 {
        StringDaySolution::to_number(self)
    }
}

pub fn get_days() -> Vec<Box<dyn StringDaySolution>> {
    vec![
        Box::new(day01::Day {}),
        Box::new(day02::Day {}),
        Box::new(day03::Day {}),
        Box::new(day04::Day {}),
        Box::new(day05::Day {}),
        Box::new(day06::Day {}),
    ]
}
