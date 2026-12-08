fn extension(password: &str, n: usize) -> String {
    password[(n - 1)..((n - 1) + n)].chars().rev().collect()
}

pub fn part_1(input: &str) -> String {
    let mut input = input.lines().map(|line| line.split(": ").nth(1).unwrap());
    let seed = input.next().unwrap();
    let password_start: usize = input.next().unwrap().parse().unwrap();
    let password_length: usize = input.next().unwrap().parse().unwrap();

    let mut password = seed.to_string();

    {
        let mut n = 1;
        while password.len() < password_start + password_length {
            let next_extension = extension(&password, n);
            password.push_str(&next_extension);
            n += 1;
        }
    }

    password[(password_start - 1)..(password_start - 1 + password_length)].to_string()
}

fn reverse_lookup(index: usize, seed: &str) -> char {
    let seed_len = seed.len();
    let mut index = index;

    while index >= seed.len() {
        let generated_length = index - seed_len;
        let t = ((seed_len * generated_length + 1).isqrt() - 1) / 2;
        let a = (t + 1) * (t + 2) / 2 - generated_length - 1;
        index = t + a;
    }

    seed.chars().nth(index).unwrap()
}

/// Looked up the math at https://github.com/Withered-Flower-0422/Aoc2026/blob/main/Solutions/Day08.cs
pub fn part_2(input: &str) -> String {
    let mut input = input.lines().map(|line| line.split(": ").nth(1).unwrap());
    let seed = input.next().unwrap();
    let password_start: usize =
        100000000000000usize + input.next().unwrap().parse::<usize>().unwrap();
    let password_length: usize = input.next().unwrap().parse().unwrap();

    let password: String = (password_start - 1..password_start + password_length - 1)
        .map(|index| reverse_lookup(index, seed))
        .collect();

    password
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_extension() {
        [
            ("abc", 1usize, "a"),
            ("abc", 2, "cb"),
            ("abcde", 3, "edc"),
            (
                "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde",
                10,
                "acbedeaccd",
            ),
        ]
        .into_iter()
        .for_each(|(password, n, expected_extension)| {
            assert_eq!(expected_extension.to_owned(), super::extension(password, n))
        });
    }

    #[test]
    fn test_part_1() {
        let example_input = "\
Seed: abcde
Password start: 60
Password length: 8";

        let example_password = super::part_1(example_input);
        assert_eq!("dceacbed", &example_password);
    }

    #[test]
    fn numbered_part_2() {
        let mut password = "0123456789".to_owned();
        for n in 1..30 {
            let next_extension = super::extension(&password, n);
            password.push_str(&next_extension);
            eprintln!("{:2}: {}", n, password)
        }
    }
}
