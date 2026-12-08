use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    ops::{Add, Mul},
    sync::{LazyLock, RwLock},
};

use regex::Regex;
use z3::{Solver, ast::Real};

#[derive(Debug, Hash, PartialEq, Eq, Clone)]
pub struct Position(i64, i64);

#[derive(Debug, Hash, PartialEq, Eq, PartialOrd, Ord, Clone)]
struct Location<'a>(&'a str);

#[derive(Debug, Hash, PartialEq, Eq)]
enum Relationship<'a> {
    Constant {
        id: Location<'a>,
        position: Position,
    },
    Offset {
        id: Location<'a>,
        offset: (i64, i64),
        relative_to: Location<'a>,
    },
    Between {
        id: Location<'a>,
        relative_to: (Location<'a>, Location<'a>),
    },
}

impl<'a> Relationship<'a> {
    #[allow(dead_code)]
    fn as_id(&self) -> &Location<'_> {
        match self {
            Relationship::Constant { id, position: _ } => id,
            Relationship::Offset {
                id,
                offset: _,
                relative_to: _,
            } => id,
            Relationship::Between { id, relative_to: _ } => id,
        }
    }

    fn locations(&self) -> Vec<&Location<'_>> {
        match self {
            Relationship::Constant { id, position: _ } => vec![id],
            Relationship::Offset {
                id,
                offset: _,
                relative_to,
            } => vec![id, relative_to],
            Relationship::Between { id, relative_to } => vec![id, &relative_to.0, &relative_to.1],
        }
    }
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{},{}", self.0, self.1))
    }
}

static RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:(?<id_1>\S+) is at (?<location_x>-?\d+),(?<location_y>-?\d+)|(?<id_2>\S+) is (?<offset_x>(?:\+|-)\d+),(?<offset_y>(?:\+|-)\d+) from (?<relative_to>\S+)|(?<id_3>\S+) is between (?<relative_1>\S+) and (?<relative_2>\S+))$",
    )
    .unwrap()
});

fn parse_line(line: &str) -> Relationship<'_> {
    let caps = RE.captures(line).unwrap();

    match (
        caps.name("id_1")
            .or(caps.name("id_2"))
            .or(caps.name("id_3"))
            .map(|m| m.as_str()),
        caps.name("location_x")
            .or(caps.name("offset_x"))
            .map(|m| m.as_str().parse::<i64>().unwrap()),
        caps.name("location_y")
            .or(caps.name("offset_y"))
            .map(|m| m.as_str().parse::<i64>().unwrap()),
        caps.name("relative_to")
            .or(caps.name("relative_1"))
            .map(|m| m.as_str()),
        caps.name("relative_2").map(|m| m.as_str()),
    ) {
        (Some(id), Some(location_x), Some(location_y), None, None) => Relationship::Constant {
            id: Location(id),
            position: Position(location_x, location_y),
        },
        (Some(id), Some(offset_x), Some(offset_y), Some(relative), None) => Relationship::Offset {
            id: Location(id),
            offset: (offset_x, offset_y),
            relative_to: Location(relative),
        },
        (Some(id), None, None, Some(relative_1), Some(relative_2)) => Relationship::Between {
            id: Location(id),
            relative_to: (Location(relative_1), Location(relative_2)),
        },
        _ => unreachable!("by construction"),
    }
}

fn solve_position(input: &str, target: &Location) -> Position {
    let unplaced_statements: HashSet<_> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(parse_line)
        .collect();

    let mut bag_of_positions = HashMap::<Location, (z3::ast::Real, z3::ast::Real)>::new();

    let solver = Solver::new();

    fn make_rational(num: i64) -> z3::ast::Real {
        z3::ast::Real::from_rational(num, 1)
    }

    unplaced_statements.iter().for_each(|statement| {
        statement.locations().into_iter().for_each(|location| {
            bag_of_positions.entry(location.clone()).or_insert((
                Real::fresh_const(&format!("{}.x", location.0)),
                Real::fresh_const(&format!("{}.y", location.0)),
            ));
        });

        match statement {
            Relationship::Constant { id, position } => {
                let (id_x, id_y) = bag_of_positions.get(id).unwrap();
                solver.assert(id_x.eq(make_rational(position.0)));
                solver.assert(id_y.eq(make_rational(position.1)));
            }
            Relationship::Offset {
                id,
                offset,
                relative_to,
            } => {
                let (id_x, id_y) = bag_of_positions.get(id).unwrap();
                let (other_x, other_y) = bag_of_positions.get(relative_to).unwrap();

                solver.assert((id_x - make_rational(offset.0)).eq(other_x));
                solver.assert((id_y - make_rational(offset.1)).eq(other_y));
            }
            Relationship::Between { id, relative_to } => {
                let (center_x, center_y) = bag_of_positions.get(id).unwrap();
                let (other_x_sum, other_y_sum): (Vec<&Real>, Vec<&Real>) =
                    [&relative_to.0, &relative_to.1]
                        .into_iter()
                        .map(|id| {
                            let parts = bag_of_positions.get(id).unwrap();

                            (&parts.0, &parts.1)
                        })
                        .unzip();

                [(center_x, other_x_sum), (center_y, other_y_sum)]
                    .into_iter()
                    .for_each(|(center, other)| {
                        solver.assert(
                            other
                                .into_iter()
                                .fold(make_rational(0), |acc, value| acc.add(value))
                                .eq(center.mul(make_rational(2))),
                        );
                    });
            }
        }
    });

    fn pair_of_reals_to_position(reals: (Real, Real)) -> Position {
        let x = Real::as_rational(&reals.0).unwrap();
        let x = x.0 / x.1;
        let y = Real::as_rational(&reals.1).unwrap();
        let y = y.0 / y.1;

        Position(x, y)
    }

    let position = solver
        .solutions(bag_of_positions.get(target).unwrap(), true)
        .next()
        .unwrap();

    pair_of_reals_to_position(position)
}

fn compute_positions<'a>(input: &'a str, until: &Location) -> HashMap<Location<'a>, Position> {
    let mut unplaced_statements: HashSet<_> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(parse_line)
        .collect();

    let positions: RwLock<HashMap<Location, Position>> = RwLock::new(HashMap::with_capacity(800));

    'outer: while !positions.read().unwrap().contains_key(until) {
        let last_count = unplaced_statements.len();
        for next_to_place in unplaced_statements.extract_if(|s| {
            let positions = positions.read().unwrap();
            match s {
                Relationship::Constant { id: _, position: _ } => true,
                Relationship::Offset {
                    id,
                    offset: _,
                    relative_to,
                } => positions.contains_key(relative_to) || positions.contains_key(id),
                Relationship::Between { id, relative_to } => {
                    [id, &relative_to.0, &relative_to.1]
                        .iter()
                        .filter(|r| positions.contains_key(r))
                        .count()
                        >= 2
                }
            }
        }) {
            let mut positions = positions.write().unwrap();
            let is_target = next_to_place.as_id() == until;
            let (id, position): (Location, Position) = match next_to_place {
                Relationship::Constant { id, position } => (id, position),
                Relationship::Offset {
                    id,
                    offset,
                    relative_to,
                } => match (positions.get(&id), positions.get(&relative_to)) {
                    (None, Some(second)) => {
                        (id, Position(second.0 + offset.0, second.1 + offset.1))
                    }
                    (Some(first), None) => (
                        relative_to,
                        Position(first.0 - offset.0, first.1 - offset.1),
                    ),
                    _ => unreachable!("by construction"),
                },
                Relationship::Between { id, relative_to } => {
                    match (
                        positions.get(&id),
                        (relative_to.0.clone(), positions.get(&relative_to.0)),
                        (relative_to.1.clone(), positions.get(&relative_to.1)),
                    ) {
                        (None, (_, Some(left)), (_, Some(right))) => {
                            let position_sum = [left, right]
                                .iter()
                                .fold((0, 0), |acc, next| (acc.0 + next.0, acc.1 + next.1));
                            let new_pos = Position(position_sum.0 / 2, position_sum.1 / 2);
                            (id, new_pos)
                        }
                        (Some(center), (_, Some(existing_pos)), (missing_id, None))
                        | (Some(center), (missing_id, None), (_, Some(existing_pos))) => {
                            let offset = (existing_pos.0 - center.0, existing_pos.1 - center.1);
                            let new_pos = Position(center.0 - offset.0, center.1 - offset.1);
                            debug_assert_ne!(offset, (new_pos.0, new_pos.1));
                            (missing_id, new_pos)
                        }
                        _ => unreachable!("by construction"),
                    }
                }
            };
            positions.insert(id, position);
            if is_target {
                break 'outer;
            }
        }
        if last_count == unplaced_statements.len() {
            let mut shared_betweens = HashMap::<(Location, Location), HashSet<Location>>::new();
            for unplaced_statement in unplaced_statements.iter() {
                if let Relationship::Between { id, relative_to } = unplaced_statement {
                    let key = if relative_to.0 <= relative_to.1 {
                        relative_to.clone()
                    } else {
                        (relative_to.1.clone(), relative_to.0.clone())
                    };

                    shared_betweens
                        .entry(key)
                        .and_modify(|c| {
                            c.insert(id.clone());
                        })
                        .or_insert(HashSet::from_iter(vec![id.clone()]));
                }
            }
            dbg!(
                shared_betweens
                    .iter()
                    .filter(|(_, betweens)| betweens.len() >= 2)
                    .collect::<Box<[_]>>()
            );
            dbg!(shared_betweens.len());
            panic!("looped without having placed another location. infinite loop detected.")
        }
    }

    positions.into_inner().unwrap()
}

fn compute_position(input: &str, position: &Location) -> Position {
    compute_positions(input, position)
        .get(position)
        .unwrap()
        .clone()
}

pub fn part_1(input: &str) -> Position {
    let target = Location("SHOVEL");
    compute_position(input, &target)
}

pub fn part_2(input: &str) -> Position {
    let target = Location("X");
    solve_position(input, &target)
}
