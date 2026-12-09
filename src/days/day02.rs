use core::panic;
use std::collections::HashMap;

const LEN: usize = 6;

fn cycle_index(color: char) -> i64 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid color: '{:?}'", color),
    }
}

pub fn part_1(input: &str) -> Option<i64> {
    let mut pos: i64 = 0;

    for char in input.chars().filter(|c| !c.is_whitespace()) {
        let next_at_index = cycle_index(char);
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

pub fn part_2(input: &str) -> Option<i64> {
    let mut counts: HashMap<char, i64> = HashMap::new();

    for w in input.chars() {
        let count = *counts.get(&w).unwrap_or(&0);
        counts.insert(w, count + 1);
    }

    let mut pos = 0;
    for w in "rvbgyo".chars() {
        if let Some(count) = counts.get(&w) {
            let next_at_index = cycle_index(w);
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

#[cfg(test)]
mod test {
    use super::{part_1, part_2};

    #[test]
    fn example_part_1() {
        assert_eq!(6, part_1("r").unwrap());
        assert_eq!(7, part_1("ro").unwrap());
        assert_eq!(11, part_1("roygbv").unwrap());
        assert_eq!(30, part_1("vbgyor").unwrap());
        assert_eq!(35, part_1("vvvvvv").unwrap());
    }

    #[test]
    fn example_part_2() {
        assert_eq!(32, part_2("rybryb").unwrap());
        assert_eq!(33, part_2("vrvbvg").unwrap());
        assert_eq!(55, part_2("groovyyoyo").unwrap());
        assert_eq!(103, part_2("roygbvroygbvroygbv").unwrap());
    }
}
