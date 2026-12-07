use crate::day::{DayNumbered, Part1Solver, Part2Solver};

pub struct Day;

impl Day {
    fn determine_barcode_length(line: &str) -> usize {
        'outer: for length in 1..=line.len() {
            let mut template: Box<[char]> = line[0..length].chars().collect();

            for (i, c) in line.chars().enumerate() {
                if c == '?' {
                    continue;
                } else if template[i % length] == '?' {
                    template[i % length] = c
                } else if template[i % length] == c {
                    continue;
                } else {
                    continue 'outer;
                }
            }

            return length;
        }

        unreachable!()
    }
}

impl DayNumbered for Day {
    fn to_number(&self) -> u8 {
        4
    }
}

impl Part1Solver for Day {
    type Output = i64;
    fn run(&self, input: &str) -> Option<i64> {
        let total = input
            .lines()
            .map(|line| Day::determine_barcode_length(line) as i64)
            .sum();

        Some(total)
    }
}
impl Part2Solver for Day {
    type Output = i64;
    fn run(&self, input: &str) -> Option<i64> {
        Some(Day::determine_barcode_length(&input.replace("\n", "")) as i64)
    }
}

#[cfg(test)]
mod test {
    use crate::day::DaySolution;

    pub const D: super::Day = super::Day {};

    #[test]
    pub fn example_1() {
        for case in [("rgbrgbrgb", 3), ("???????????????", 1)] {
            assert_eq!(case.1, D.run_first(case.0).unwrap());
        }
    }
}
