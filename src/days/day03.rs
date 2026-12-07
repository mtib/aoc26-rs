use crate::day::{DayNumbered, Part1Solver, Part2Solver};

pub struct Day;

impl DayNumbered for Day {
    fn to_number(&self) -> u8 {
        3
    }
}

impl Part1Solver for Day {
    type Output = i64;
    fn run(&self, input: &str) -> Option<i64> {
        let lines: Box<[Box<[char]>]> = input
            .split('\n')
            .filter(|line| !line.is_empty())
            .map(|line| line.chars().collect())
            .collect();

        let width = lines[0].len();
        let height = lines.len();

        let mut count = 0;
        for x1 in 0..width {
            for y1 in 0..height {
                if lines[y1][x1] != '#' {
                    continue;
                }
                for side_length in 1..=((width - x1).min(height - y1) - 1) {
                    let x2 = x1 + side_length;
                    let y2 = y1 + side_length;

                    if lines[y1][x2] != '#' {
                        continue;
                    }
                    if lines[y2][x1] != '#' {
                        continue;
                    }
                    if lines[y2][x2] != '#' {
                        continue;
                    }

                    count += 1;
                }
            }
        }

        Some(count)
    }
}

impl Part2Solver for Day {
    type Output = i64;
    fn run(&self, input: &str) -> Option<i64> {
        let lines: Box<[Box<[char]>]> = input
            .split('\n')
            .filter(|line| !line.is_empty())
            .map(|line| line.chars().collect())
            .collect();

        let width = lines[0].len() as isize;
        let height = lines.len() as isize;

        let check = |x: isize, y: isize| {
            if !(0..width).contains(&x) || !(0..height).contains(&y) {
                return false;
            }
            lines[y as usize][x as usize] == '#'
        };

        let mut count = 0;
        for x1 in 0..(width - 1) {
            for y1 in 0..(height - 1) {
                if !check(x1, y1) {
                    continue;
                }
                for side_length_1 in 1..=(width - x1 - 1) {
                    for side_length_2 in 0..=(height - y1 - 1) {
                        let x2 = x1 + side_length_1;
                        let y2 = y1 + side_length_2;

                        let x3 = x2 - side_length_2;
                        let y3 = y2 + side_length_1;

                        let x4 = x3 - side_length_1;
                        let y4 = y3 - side_length_2;

                        if [(x2, y2), (x3, y3), (x4, y4)]
                            .iter()
                            .any(|(x, y)| !check(*x, *y))
                        {
                            continue;
                        }

                        count += 1;
                    }
                }
            }
        }

        Some(count)
    }
}

#[cfg(test)]
mod test {
    use crate::{day::DaySolution, days::day03::Day};

    const TWO_1: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const TWO_2: &str = "\
.##..
.##.#
.....
#.##.
..##.";

    const FIVE: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    const THIRTY: &str = "\
#####
#####
#####
#####
#####";

    const DAY: Day = Day {};

    #[test]
    fn example_1() {
        let cases = [(TWO_1, 2), (TWO_2, 2), (FIVE, 5), (THIRTY, 30)];

        for case in cases {
            assert_eq!(case.1, DAY.run_first(case.0).unwrap());
        }
    }

    #[test]
    fn example_2() {
        let cases = [
            (
                "\
.#...
....#
.....
#....
...#.",
                1,
            ),
            (
                "\
..#..
.....
#...#
.....
..#..",
                1,
            ),
            (
                "\
....#..
.......
#......
.......
......#
.......
..#....",
                1,
            ),
            (
                "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
                6,
            ),
            (
                "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
                6,
            ),
            (
                "\
#.###
.##.#
##.##
.#.#.
.##.#",
                5,
            ),
            (
                "\
#######
#######
#######
#######
#######
#######
#######
",
                196,
            ),
        ];

        for (i, &(case, expected)) in cases.iter().enumerate() {
            assert_eq!(expected, DAY.run_second(case).unwrap(), "case {}", i + 1);
        }
    }
}
