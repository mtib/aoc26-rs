use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    ops::Mul,
    sync::{LazyLock, RwLock},
};

use regex::Regex;
use z3::Solver;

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

    /// true if the position of all locations is guaranteed integer
    fn is_int(&self) -> bool {
        match self {
            Relationship::Constant { id: _, position: _ } => true,
            Relationship::Offset {
                id: _,
                offset: _,
                relative_to: _,
            } => false,
            Relationship::Between {
                id: _,
                relative_to: _,
            } => false,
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

enum Z3Position {
    Integer { x: z3::ast::Int, y: z3::ast::Int },
    Real { x: z3::ast::Real, y: z3::ast::Real },
}

impl Z3Position {
    fn new_named_int(name: &str) -> Z3Position {
        Self::Integer {
            x: z3::ast::Int::fresh_const(&format!("{}_x", name)),
            y: z3::ast::Int::fresh_const(&format!("{}_y", name)),
        }
    }
    fn new_named_real(name: &str) -> Z3Position {
        Self::Real {
            x: z3::ast::Real::fresh_const(&format!("{}_x", name)),
            y: z3::ast::Real::fresh_const(&format!("{}_y", name)),
        }
    }

    fn as_int_tuple(&self) -> (&z3::ast::Int, &z3::ast::Int) {
        match self {
            Z3Position::Integer { x, y } => (x, y),
            Z3Position::Real { x: _, y: _ } => unimplemented!(),
        }
    }

    fn x_as_real(&self) -> z3::ast::Real {
        match self {
            Z3Position::Integer { x, y: _ } => x.to_real(),
            Z3Position::Real { x, y: _ } => x.to_owned(),
        }
    }

    fn y_as_real(&self) -> z3::ast::Real {
        match self {
            Z3Position::Integer { x: _, y } => y.to_real(),
            Z3Position::Real { x: _, y } => y.to_owned(),
        }
    }

    fn assert_eq(&self, solver: &Solver, position: &Position) {
        match self {
            Z3Position::Integer { x, y } => {
                solver.assert(x.eq(position.0));
                solver.assert(y.eq(position.1));
            }
            Z3Position::Real { x, y } => {
                solver.assert(x.eq(z3::ast::Int::from_i64(position.0).to_real()));
                solver.assert(y.eq(z3::ast::Int::from_i64(position.1).to_real()));
            }
        }
    }

    fn assert_offset(&self, solver: &Solver, offset: (i64, i64), other: &Z3Position) {
        if let (
            Z3Position::Integer {
                x: self_x,
                y: self_y,
            },
            Z3Position::Integer {
                x: other_x,
                y: other_y,
            },
        ) = (self, other)
        {
            solver.assert((self_x - offset.0).eq(other_x));
            solver.assert((self_y - offset.1).eq(other_y));
        } else {
            solver.assert(
                (self.x_as_real() - z3::ast::Int::from_i64(offset.0).to_real())
                    .eq(other.x_as_real()),
            );
            solver.assert(
                (self.y_as_real() - z3::ast::Int::from_i64(offset.1).to_real())
                    .eq(other.y_as_real()),
            );
        }
    }

    fn assert_between(&self, solver: &Solver, others: (&Z3Position, &Z3Position)) {
        solver.assert(
            (self.x_as_real().mul(z3::ast::Int::from_i64(2).to_real()))
                .eq(others.0.x_as_real() + others.1.x_as_real()),
        );
        solver.assert(
            (self.y_as_real().mul(z3::ast::Int::from_i64(2).to_real()))
                .eq(others.0.y_as_real() + others.1.y_as_real()),
        );
    }
}

fn solve_position(input: &str, target: &Location) -> Position {
    let unplaced_statements: HashSet<_> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(parse_line)
        .collect();

    let mut bag_of_positions = HashMap::<Location, Z3Position>::new();

    let solver = Solver::new();

    unplaced_statements.iter().for_each(|statement| {
        statement.locations().into_iter().for_each(|location| {
            if bag_of_positions.contains_key(location) {
                return;
            }
            let use_int = statement.is_int() || location == target;
            let z3_position = if use_int {
                Z3Position::new_named_int(location.0)
            } else {
                Z3Position::new_named_real(location.0)
            };
            bag_of_positions.insert(location.clone(), z3_position);
        });

        match statement {
            Relationship::Constant { id, position } => {
                bag_of_positions
                    .get(id)
                    .unwrap()
                    .assert_eq(&solver, position);
            }
            Relationship::Offset {
                id,
                offset,
                relative_to,
            } => {
                let id = bag_of_positions.get(id).unwrap();
                let other = bag_of_positions.get(relative_to).unwrap();

                id.assert_offset(&solver, *offset, other);
            }
            Relationship::Between { id, relative_to } => {
                let center = bag_of_positions.get(id).unwrap();
                let others = (
                    bag_of_positions.get(&relative_to.0).unwrap(),
                    bag_of_positions.get(&relative_to.1).unwrap(),
                );
                center.assert_between(&solver, others);
            }
        }
    });

    let position = solver
        .solutions(bag_of_positions.get(target).unwrap().as_int_tuple(), true)
        .next()
        .unwrap();

    Position(position.0.as_i64().unwrap(), position.1.as_i64().unwrap())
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
