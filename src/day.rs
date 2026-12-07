use std::fmt::Display;

pub trait DaySolution: DayNumbered + Part1Solver + Part2Solver {
    fn run_first(&self, input: &str) -> Option<<Self as Part1Solver>::Output> {
        Part1Solver::run(self, input)
    }
    fn run_second(&self, input: &str) -> Option<<Self as Part2Solver>::Output> {
        Part2Solver::run(self, input)
    }
}

pub trait DayNumbered {
    fn to_number(&self) -> u8;
}

pub trait Part1Solver {
    type Output: Display;
    fn run(&self, _input: &str) -> Option<Self::Output> {
        None
    }
}

pub trait Part2Solver {
    type Output: Display;
    fn run(&self, _input: &str) -> Option<Self::Output> {
        None
    }
}

impl<T> DaySolution for T where T: DayNumbered + Part1Solver + Part2Solver {}
