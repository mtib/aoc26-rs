#![allow(dead_code)]
use std::collections::HashSet;

use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

use crate::days::day09::ConnectionDirection::{Down, Left, Right, Up};

#[derive(Debug)]
struct Mainboard {
    map: Vec<Vec<Tile>>,
}

impl Mainboard {
    fn new(input: &str) -> Self {
        let _ = input;
        let map = input
            .lines()
            .map(|line| line.chars().map(Into::<Tile>::into).collect())
            .collect();
        Mainboard { map }
    }

    fn get(&self, x: usize, y: usize) -> &Tile {
        &self.map[y][x]
    }

    fn price(&self) -> usize {
        self.map
            .par_iter()
            .enumerate()
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(|(x, tile)| {
                        let mult = 1 + x * 1000 + y;
                        mult * tile.price()
                    })
                    .sum::<usize>()
            })
            .sum()
    }
}

#[derive(Hash, Debug, PartialEq, Eq)]
enum ConnectionDirection {
    Up,
    Right,
    Down,
    Left,
}

#[derive(Debug)]
enum Tile {
    /// No trace possible "#"
    Obstruction,
    /// Unknown "."
    Damaged,
    /// "|", "-" or "F", "7", "J", "L"
    Connection { set: HashSet<ConnectionDirection> },
}

impl Tile {
    fn is_connection_of(&self, a: &ConnectionDirection, b: &ConnectionDirection) -> bool {
        if let Self::Connection { set } = self {
            set.contains(a) && set.contains(b)
        } else {
            false
        }
    }

    fn connection_of(a: ConnectionDirection, b: ConnectionDirection) -> Self {
        debug_assert!(a != b);
        Self::Connection { set: [a, b].into() }
    }

    fn is_char(&self, c: char) -> bool {
        Into::<char>::into(self) == c
    }
}

impl Tile {
    fn price(&self) -> usize {
        match self {
            Tile::Obstruction => 0,
            Tile::Damaged => 0,
            Tile::Connection { .. } => {
                if self.is_connection_of(&Up, &Down) {
                    // |
                    2
                } else if self.is_connection_of(&Left, &Right) {
                    // -
                    3
                } else if self.is_connection_of(&Right, &Down) {
                    // F
                    5
                } else if self.is_connection_of(&Down, &Left) {
                    // 7
                    7
                } else if self.is_connection_of(&Up, &Right) {
                    // L
                    11
                } else if self.is_connection_of(&Up, &Left) {
                    // J
                    13
                } else {
                    unreachable!("by construction")
                }
            }
        }
    }
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Tile::connection_of(Up, Down),
            '-' => Tile::connection_of(Left, Right),
            'F' => Tile::connection_of(Right, Down),
            '7' => Tile::connection_of(Down, Left),
            'J' => Tile::connection_of(Up, Left),
            'L' => Tile::connection_of(Up, Right),
            _ => unreachable!("by construction"),
        }
    }
}

impl From<&Tile> for char {
    fn from(tile: &Tile) -> Self {
        match tile {
            Tile::Obstruction => '#',
            Tile::Damaged => '.',
            Tile::Connection { .. } => {
                if tile.is_connection_of(&Up, &Down) {
                    '|'
                } else if tile.is_connection_of(&Left, &Right) {
                    '-'
                } else if tile.is_connection_of(&Right, &Down) {
                    'F'
                } else if tile.is_connection_of(&Down, &Left) {
                    '7'
                } else if tile.is_connection_of(&Up, &Left) {
                    'J'
                } else if tile.is_connection_of(&Up, &Right) {
                    'L'
                } else {
                    unreachable!("by construction")
                }
            }
        }
    }
}

pub fn part_1(input: &str) -> i64 {
    let _ = input;
    0
}

#[cfg(test)]
mod test {
    use crate::days::day09::Mainboard;

    #[test]
    fn create_mainboard() {
        Mainboard::new("");
    }

    #[test]
    fn price_examples() {
        [
            (
                "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J",
                1853455,
            ),
            (
                "\
F-7
|#|
L-J",
                50104,
            ),
        ]
        .into_iter()
        .for_each(|(input, expected_price)| {
            let price = dbg!(Mainboard::new(input)).price();
            assert_eq!(expected_price, price);
        });
    }
}
