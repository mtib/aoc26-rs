use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    sync::{LazyLock, RwLock},
};

use regex::Regex;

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
    fn as_id(&'a self) -> &'a Location<'a> {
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

fn compute_positions<'a>(input: &'a str, until: &Location) -> HashMap<Location<'a>, Position> {
    let mut unplaced_statements: HashSet<_> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(parse_line)
        .collect();

    // deal with lines
    {
        // a-b-c a-d-c => b=d
        let mut duplicate_lines = HashMap::<(Location, Location), HashSet<Location>>::new();
        for unplaced_statement in unplaced_statements.iter() {
            if let Relationship::Between { id, relative_to } = unplaced_statement {
                let key = if relative_to.0 <= relative_to.1 {
                    relative_to.clone()
                } else {
                    (relative_to.1.clone(), relative_to.0.clone())
                };

                duplicate_lines
                    .entry(key)
                    .and_modify(|c| {
                        c.insert(id.clone());
                    })
                    .or_insert(HashSet::from_iter(vec![id.clone()]));
            }
        }
        duplicate_lines
            .iter()
            .filter(|(_, identical_locations)| identical_locations.len() >= 2)
            .for_each(|(_, identical_locations)| {
                let mut iter = identical_locations.iter();
                let mut last = iter.next().unwrap();
                for next in iter {
                    unplaced_statements.insert(Relationship::Offset {
                        id: next.clone(),
                        offset: (0, 0),
                        relative_to: last.clone(),
                    });
                    last = next;
                }
            });

        // there could be more here:
        // a-b-c & a-b-d => c=d
    }

    // deal with triangles
    {
        // a-b-c c+x=d a-e-d => b+y=e
        // todo
    }

    // deal with quads
    {
        // a-b-c d-e-f a+x=d c+y=f => b+z=e
        // a-b-c d-e-f a+x=d b+y=e => c+z=f
        // a-b-c d-e-f a+x=d b+y=f => my head hurts
        // todo
    }

    // cry
    {
        // todo
    }

    // realize I'm entering this territory:
    // https://www.reddit.com/r/adventofcode/s/9w4TtPmn6Y
    // and my time is too valuable for it, so I'll use
    // https://docs.rs/z3/latest/z3/
    // when I get around to it instead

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
    let _ = input;
    /*
    let target = Location("X");
    compute_position(input, &target)
    */
    Position(0, 0)
}
