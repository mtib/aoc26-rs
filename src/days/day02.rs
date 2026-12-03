use core::panic;
use std::collections::HashMap;

use crate::common::DaySolution;

const WAYPOINTS: &'static str = "roygbv";

pub struct Day {
    #[allow(dead_code)]
    waypoints: Box<[char]>,
    len: usize,
}

impl Day {
    pub fn new() -> Self {
        let waypoints: Box<[char]> = WAYPOINTS.chars().collect();
        Day {
            len: waypoints.len(),
            waypoints,
        }
    }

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

impl DaySolution for Day {
    fn to_number(&self) -> u8 {
        2
    }

    fn run_first(&self, input: &str) -> Option<i64> {
        let mut pos: i64 = 0;

        for char in input.chars() {
            let next_at_index = self.cycle_index(char);
            let current_cycle_index = pos % self.len as i64;

            let step = if next_at_index > current_cycle_index {
                next_at_index - current_cycle_index
            } else {
                self.len as i64 + next_at_index - current_cycle_index
            };
            pos += step
        }

        Some(pos)
    }

    #[cfg(false)]
    fn run_second(&self, input: &str) -> Option<i64> {
        let mut counts: HashMap<char, i64> = HashMap::new();

        for w in input.chars() {
            let count = *counts.get(&w).unwrap_or(&0);
            counts.insert(w, count + 1);
        }

        let seen_colors = counts.keys().len();
        let distance = self.waypoints
            .iter()
            .map(|w| {
                // w->w distance == full wrap arounds
                let count = counts.get(&w);
                match count {
                    Some(count) => (count - 1) * self.len as i64,
                    None => 0,
                }
            })
            .sum::<i64>()
            + (seen_colors * (self.len - 1)) as i64 // w -> w-1 == short wrap arounds
            -1;
        //- (self.len - seen_colors) as i64; // distance missed by short stepping

        // 4796 too low
        Some(distance)
    }

    fn run_second(&self, input: &str) -> Option<i64> {
        let mut counts: HashMap<char, i64> = HashMap::new();

        for w in input.chars() {
            let count = *counts.get(&w).unwrap_or(&0);
            counts.insert(w, count + 1);
        }

        let mut pos = 0;
        for w in "rvbgyo".chars() {
            match counts.get(&w) {
                Some(count) => {
                    let next_at_index = self.cycle_index(w);
                    let current_cycle_index = pos % self.len as i64;

                    let step = if next_at_index > current_cycle_index {
                        next_at_index - current_cycle_index
                    } else {
                        self.len as i64 + next_at_index - current_cycle_index
                    };
                    pos += step + (count - 1).max(0) * self.len as i64;
                }
                None => {}
            }
        }

        Some(pos)
    }
}

#[cfg(test)]
mod test {
    use crate::{common::DaySolution, days::day02::Day};

    #[test]
    fn part_1() {
        let day = Day::new();
        assert_eq!(6, day.run_first("r").unwrap());
        assert_eq!(7, day.run_first("ro").unwrap());
        assert_eq!(11, day.run_first("roygbv").unwrap());
        assert_eq!(30, day.run_first("vbgyor").unwrap());
        assert_eq!(35, day.run_first("vvvvvv").unwrap());
    }

    #[test]
    fn part_2() {
        let day = Day::new();
        assert_eq!(32, day.run_second("rybryb").unwrap());
        assert_eq!(33, day.run_second("vrvbvg").unwrap());
        assert_eq!(55, day.run_second("groovyyoyo").unwrap());
        assert_eq!(103, day.run_second("roygbvroygbvroygbv").unwrap());
    }
}
