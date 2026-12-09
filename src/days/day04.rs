use rayon::prelude::*;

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

pub fn part_1(input: &str) -> Option<i64> {
    let total = input
        .lines()
        .par_bridge()
        .map(|line| determine_barcode_length(line) as i64)
        .sum();

    Some(total)
}
pub fn part_2(input: &str) -> Option<i64> {
    Some(determine_barcode_length(&input.replace("\n", "")) as i64)
}

#[cfg(test)]
mod test {
    #[test]
    pub fn example_1() {
        for case in [("rgbrgbrgb", 3), ("???????????????", 1)] {
            assert_eq!(case.1, super::part_1(case.0).unwrap());
        }
    }
}
