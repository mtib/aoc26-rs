use std::collections::HashMap;

use crate::day::{DayNumbered, Part1Solver, Part2Solver};

pub struct Day;

impl Day {
    fn counted_lines(input: &str) -> Vec<(&str, i64)> {
        let mut occurrences: HashMap<&str, i64> = HashMap::new();

        let lines = input.split("\n").filter(|line| !line.is_empty());

        for line in lines {
            let num_occur = occurrences.get(line).unwrap_or(&0);
            occurrences.insert(line, num_occur + 1);
        }

        let mut occurrences: Vec<(&str, i64)> = occurrences.into_iter().collect();
        occurrences.sort_by_key(|&(_, count)| count);

        occurrences
    }
}

impl DayNumbered for Day {
    fn to_number(&self) -> u8 {
        1
    }
}

impl Part1Solver for Day {
    fn run(&self, input: &str) -> Option<i64> {
        let result = Day::counted_lines(input)
            .iter()
            .rev()
            .take(3)
            .fold(1, |acc, &(k, _)| acc * k.parse::<i64>().unwrap());

        Some(result)
    }

    type Output = i64;
}

impl Part2Solver for Day {
    fn run(&self, input: &str) -> Option<i64> {
        let result = Day::counted_lines(input)
            .iter()
            .take(3)
            .fold(1, |acc, &(k, _)| acc * k.parse::<i64>().unwrap());

        Some(result)
    }

    type Output = i64;
}
