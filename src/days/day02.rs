use core::panic;
use std::collections::HashMap;

use crate::day::{DayNumbered, Part1Solver, Part2Solver};

const LEN: usize = 6;

pub struct Day {}

impl Day {
    fn cycle_index(&self, color: char) -> i64 {
        match color {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("invalid color"),
        }
    }
}

impl DayNumbered for Day {
    fn to_number(&self) -> u8 {
        2
    }
}

impl Part1Solver for Day {
    type Output = i64;

    fn run(&self, input: &str) -> Option<i64> {
        let mut pos: i64 = 0;

        for char in input.chars() {
            let next_at_index = self.cycle_index(char);
            let current_cycle_index = pos % LEN as i64;

            let step = if next_at_index > current_cycle_index {
                next_at_index - current_cycle_index
            } else {
                LEN as i64 + next_at_index - current_cycle_index
            };
            pos += step
        }

        Some(pos)
    }
}

impl Part2Solver for Day {
    type Output = i64;
    fn run(&self, input: &str) -> Option<i64> {
        let mut counts: HashMap<char, i64> = HashMap::new();

        for w in input.chars() {
            let count = *counts.get(&w).unwrap_or(&0);
            counts.insert(w, count + 1);
        }

        let mut pos = 0;
        for w in "rvbgyo".chars() {
            if let Some(count) = counts.get(&w) {
                let next_at_index = self.cycle_index(w);
                let current_cycle_index = pos % LEN as i64;

                let step = if next_at_index > current_cycle_index {
                    next_at_index - current_cycle_index
                } else {
                    LEN as i64 + next_at_index - current_cycle_index
                };
                pos += step + (count - 1).max(0) * LEN as i64;
            }
        }

        Some(pos)
    }
}

#[cfg(test)]
mod test {
    use crate::{day::DaySolution, days::day02::Day};

    #[test]
    fn part_1() {
        let day = Day {};
        assert_eq!(6, day.run_first("r").unwrap());
        assert_eq!(7, day.run_first("ro").unwrap());
        assert_eq!(11, day.run_first("roygbv").unwrap());
        assert_eq!(30, day.run_first("vbgyor").unwrap());
        assert_eq!(35, day.run_first("vvvvvv").unwrap());
    }

    #[test]
    fn part_2() {
        let day = Day {};
        assert_eq!(32, day.run_second("rybryb").unwrap());
        assert_eq!(33, day.run_second("vrvbvg").unwrap());
        assert_eq!(55, day.run_second("groovyyoyo").unwrap());
        assert_eq!(103, day.run_second("roygbvroygbvroygbv").unwrap());
    }
}
