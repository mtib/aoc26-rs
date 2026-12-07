use std::{
    collections::HashMap,
    ops::{Div, Index},
};

use crate::day::{DayNumbered, Part1Solver, Part2Solver};

pub struct Day;

#[derive(PartialEq, Eq, Debug)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace { from: i64, to: i64 },
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, num: i64) -> i64 {
        match self {
            Button::Append(n) => num * 10 + n,
            Button::Multiply(n) => num * n,
            Button::Divide(n) => num.div(n),
            Button::Replace { from, to } => num
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", num).parse().unwrap(),
            Button::Backspace => num / 10,
        }
    }
}

struct ButtonList(Box<[Button]>);

impl Index<usize> for ButtonList {
    type Output = Button;

    fn index(&self, index: usize) -> &Self::Output {
        self.0.index(index)
    }
}

impl<'a> TryFrom<&'a str> for ButtonList {
    type Error = &'static str;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        let regex = regex::Regex::new(
            r"\[(?:\*(?<mult>\d+)|(?<append>\d+)|/(?<divide>\d+)|(?<oct>oct)|(?<bksp>bksp)|(?<replace>(?<from>\d+)->(?<to>\d+)))\]",
        )
        .unwrap();
        Ok(ButtonList(
            regex
                .captures_iter(value)
                .map(|capture| {
                    ["mult", "append", "divide", "replace", "oct", "bksp"]
                        .into_iter()
                        .find_map(|name| {
                            let hit = capture.name(name)?;

                            Some(match name {
                                "mult" => Button::Multiply(hit.as_str().parse().unwrap()),
                                "append" => Button::Append(hit.as_str().parse().unwrap()),
                                "divide" => Button::Divide(hit.as_str().parse().unwrap()),
                                "replace" => Button::Replace {
                                    from: capture
                                        .name("from")
                                        .map(|m| m.as_str().parse().unwrap())
                                        .unwrap(),
                                    to: capture
                                        .name("to")
                                        .map(|m| m.as_str().parse().unwrap())
                                        .unwrap(),
                                },
                                "oct" => Button::Octal,
                                "bksp" => Button::Backspace,
                                _ => unreachable!(),
                            })
                        })
                        .unwrap()
                })
                .collect(),
        ))
    }
}

impl DayNumbered for Day {
    fn to_number(&self) -> u8 {
        5
    }
}

impl Part1Solver for Day {
    type Output = i64;
    fn run(&self, input: &str) -> Option<i64> {
        let btns = ButtonList::try_from(input).unwrap();

        let mut recipes: HashMap<i64, Box<[&Button]>> = HashMap::new();

        let mut new_found: Vec<(i64, Box<[&Button]>)> = vec![(0, Box::new([]))];

        new_found.iter().for_each(|(num, recipe)| {
            recipes.insert(*num, recipe.clone());
        });

        for _ in 1..=3 {
            let mut last_tried = new_found;
            new_found = vec![];
            last_tried.sort_by_key(|&(num, _)| num);
            last_tried.dedup_by_key(|&mut (num, _)| num);

            for next_btn in btns.0.iter() {
                for (num, recipe) in last_tried.iter() {
                    let new_num = next_btn.apply(*num);
                    if recipes.contains_key(&new_num) {
                        continue;
                    }
                    let mut new_recipe = recipe.to_vec();
                    new_recipe.push(next_btn);
                    let slice = new_recipe.into_boxed_slice();
                    new_found.push((new_num, slice.clone()));
                    recipes.insert(new_num, slice);
                }
            }
        }

        Some(recipes.keys().sum())
    }
}

impl Part2Solver for Day {
    type Output = i64;
    fn run(&self, input: &str) -> Option<i64> {
        let btns = ButtonList::try_from(input).unwrap();

        let mut recipes: HashMap<i64, Box<[&Button]>> = HashMap::new();

        let mut new_found: Vec<(i64, Box<[&Button]>)> = vec![(0, Box::new([]))];

        new_found.iter().for_each(|(num, recipe)| {
            recipes.insert(*num, recipe.clone());
        });

        loop {
            let mut last_tried = new_found;
            new_found = vec![];
            last_tried.sort_by_key(|&(num, _)| num);
            last_tried.dedup_by_key(|&mut (num, _)| num);

            for next_btn in btns.0.iter() {
                for (num, recipe) in last_tried.iter() {
                    let new_num = next_btn.apply(*num);
                    if recipes.contains_key(&new_num) || !(0..10000i64).contains(&new_num) {
                        continue;
                    }
                    let mut new_recipe = recipe.to_vec();
                    new_recipe.push(next_btn);
                    let slice = new_recipe.into_boxed_slice();
                    new_found.push((new_num, slice.clone()));
                    recipes.insert(new_num, slice);
                }
            }

            if new_found.is_empty() {
                break;
            }
        }

        Some(recipes.keys().sum())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Button::{self, Append, Backspace, Divide, Multiply},
        ButtonList,
    };

    #[test]
    fn parse() {
        let list = ButtonList::try_from("[9] [*8] [/7] [bksp]").unwrap();
        for (i, btn) in [Append(9), Multiply(8), Divide(7), Backspace]
            .iter()
            .enumerate()
        {
            assert_eq!(*btn, list[i], "{:?} {}", btn, i)
        }
    }

    #[test]
    fn apply() {
        assert_eq!(100, Button::Octal.apply(64));
        assert_eq!(909, Button::Replace { from: 1, to: 9 }.apply(101));
        assert_eq!(0, Button::Backspace.apply(5));
        assert_eq!(14, Button::Backspace.apply(149));
        assert_eq!(5, Button::Divide(10).apply(59));
        assert_eq!(90, Button::Multiply(5).apply(18))
    }
}
