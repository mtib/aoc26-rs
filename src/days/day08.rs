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

pub fn part_2(input: &str) -> String {
    let mut input = input.lines().map(|line| line.split(": ").nth(1).unwrap());
    let seed = input.next().unwrap();
    let password_start: usize =
        100000000000000usize + input.next().unwrap().parse::<usize>().unwrap();
    let password_length: usize = input.next().unwrap().parse().unwrap();

    format!("wip|{}|{}|{}", seed, password_start, password_length)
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
}
