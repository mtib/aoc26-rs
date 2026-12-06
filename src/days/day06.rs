use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

use regex::Regex;

use crate::common::DaySolution;

pub struct Day;

struct Line {
    left: i64,
    right: Box<[i64]>,
}

struct Connections {
    map: HashMap<i64, HashSet<i64>>,
}

impl Connections {
    fn new() -> Self {
        Connections {
            map: HashMap::new(),
        }
    }

    fn ids(&self) -> impl Iterator<Item = i64> {
        self.map.keys().copied()
    }

    fn add_pair(&mut self, i: i64, j: i64) {
        for (i, j) in [(i, j), (j, i)] {
            let entry = self.map.get_mut(&i);
            if let Some(entry) = entry {
                entry.insert(j);
            } else {
                self.map.insert(i, HashSet::from([j]));
            }
        }
    }

    fn get_connection_count(&self, i: i64) -> i64 {
        self.map
            .get(&i)
            .map(|conns| conns.len() as i64)
            .unwrap_or(0)
    }

    #[allow(dead_code)]
    fn is_edge(&self, i: i64) -> bool {
        self.get_connection_count(i) == 3
    }

    fn is_corner(&self, i: i64) -> bool {
        self.get_connection_count(i) == 2
    }
}

struct Map {
    /// Map of (x,y) to the id of the node.
    positions: HashMap<(i64, i64), i64>,
    size: usize,
}

impl Map {
    fn new(connections: &Connections) -> Self {
        let num_nodes = connections.ids().count();
        let size = num_nodes.isqrt();
        let mut positions: HashMap<(i64, i64), i64> = HashMap::with_capacity(num_nodes);
        let mut placed_ids = HashSet::<i64>::with_capacity(num_nodes);

        let start_id = connections
            .ids()
            .find(|&id| connections.is_corner(id))
            .unwrap();

        let start_edges: Box<_> = connections
            .map
            .get(&start_id)
            .unwrap()
            .iter()
            .copied()
            .collect();

        positions.insert((0, 0), start_id);
        positions.insert((1, 0), start_edges[0]);
        positions.insert((0, 1), start_edges[1]);

        positions.values().for_each(|id| {
            placed_ids.insert(*id);
        });

        {
            for x in 0..size as i64 {
                for y in 0..size as i64 {
                    if positions.get(&(x, y)).is_none() {
                        let above = positions.get(&(x, y - 1));
                        let left = positions.get(&(x - 1, y));

                        let above_edges = above.map(|id| connections.map.get(id).unwrap());
                        let left_edges = left.map(|id| connections.map.get(id).unwrap());

                        let id: i64 = match (above_edges, left_edges) {
                            (Some(above_edges), Some(left_edges)) => {
                                // We are "inside" (or right or bottom edge or bottom right corner)
                                *above_edges
                                    .intersection(left_edges)
                                    .filter(|id| !placed_ids.contains(id))
                                    .next()
                                    .unwrap()
                            }
                            (Some(neighbor), None) | (None, Some(neighbor)) => {
                                // We are on the left or top edge
                                // Out of `neighbor` up to two ids are not yet placed, but only one of those is an edge
                                neighbor
                                    .iter()
                                    .copied()
                                    .filter(|&id| connections.get_connection_count(id) < 4)
                                    .filter(|id| !placed_ids.contains(id))
                                    .next()
                                    .unwrap()
                            }
                            _ => unreachable!("by construction"),
                        };

                        positions.insert((x, y), id);
                        placed_ids.insert(id);
                    }
                }
            }
        }

        Map { positions, size }
    }
}

static LINE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?<left>\d+)-(?<right>((\d+),)*(\d+))$").unwrap());

impl Day {
    fn parse(input: &str) -> Vec<Line> {
        input
            .lines()
            .filter(|l| !l.is_empty())
            .map(|line| {
                let caps = LINE_REGEX.captures(line).unwrap();
                let left = caps.name("left").unwrap().as_str().parse().unwrap();
                let right = caps
                    .name("right")
                    .unwrap()
                    .as_str()
                    .split(",")
                    .map(|part| part.parse().unwrap())
                    .collect();
                Line { left, right }
            })
            .collect()
    }
}

impl DaySolution for Day {
    fn to_number(&self) -> u8 {
        6
    }

    fn run_first(&self, input: &str) -> Option<i64> {
        let mut connections = Connections::new();

        {
            let line_pairs = Day::parse(input);

            for line in line_pairs.iter() {
                let left = line.left;
                for right in &line.right {
                    connections.add_pair(left, *right);
                }
            }

            debug_assert_eq!(
                4,
                connections
                    .ids()
                    .filter(|&id| connections.is_corner(id))
                    .count()
            );
        };

        let map = Map::new(&connections);
        let index = (map.size as i64 - 1) / 2;

        Some(*map.positions.get(&(index, index)).unwrap())
    }

    fn run_second(&self, input: &str) -> Option<i64> {
        let mut connections = Connections::new();

        {
            let line_pairs = Day::parse(input);

            for line in line_pairs.iter() {
                let left = line.left;
                for right in &line.right {
                    connections.add_pair(left, *right);
                }
            }

            debug_assert_eq!(
                4,
                connections
                    .ids()
                    .filter(|&id| connections.is_corner(id))
                    .count()
            );
        };

        let map = Map::new(&connections);

        let position_pins: Vec<(i64, (i64, i64))> =
            vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
        let reversed_map = {
            let mut reversed_map = HashMap::<i64, (i64, i64)>::new();
            for (&pos, &id) in map.positions.iter() {
                reversed_map.insert(id, pos);
            }
            reversed_map
        };

        fn tuple_minus(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
            (a.0 - b.0, a.1 - b.1)
        }

        #[derive(Clone, Debug)]
        enum Operation {
            Noop,
            Rotate(u8),
            Flip,
            Translate(i64, i64),
        }

        fn rotate_ccw_around_zero(tuple: (i64, i64)) -> (i64, i64) {
            // 2,1 -> 1,-2
            (tuple.1, -tuple.0)
        }

        impl Operation {
            fn apply(&self, tuple: (i64, i64)) -> (i64, i64) {
                return match self {
                    Operation::Noop => tuple,
                    Operation::Rotate(i) => {
                        let mut tuple = tuple;
                        for _ in 0..*i {
                            tuple = rotate_ccw_around_zero(tuple);
                        }
                        tuple
                    }
                    Operation::Flip => (tuple.1, tuple.0),
                    Operation::Translate(x, y) => (tuple.0 + x, tuple.1 + y),
                };
            }

            fn apply_ordered(operations: &[Self], tuple: (i64, i64)) -> (i64, i64) {
                let mut tuple = tuple;
                for operation in operations {
                    tuple = operation.apply(tuple);
                }
                tuple
            }
        }

        fn find_adjustment_operations(
            position_pins: &Vec<(i64, (i64, i64))>,
            reversed_map: &HashMap<i64, (i64, i64)>,
        ) -> Vec<Operation> {
            let operation_attempts = {
                let base = vec![
                    vec![Operation::Noop],
                    vec![Operation::Rotate(1)],
                    vec![Operation::Rotate(2)],
                    vec![Operation::Rotate(3)],
                ];

                let mut operations = vec![];
                operations.extend(base.iter().cloned());
                operations.extend(base.into_iter().map(|mut v| {
                    v.push(Operation::Flip);
                    v
                }));

                operations
            };

            'try_operations: for mut operations in operation_attempts {
                let mut offsets = {
                    let operations = operations.as_slice();
                    position_pins.iter().map(|(id, pos)| {
                        let mut raw_pos = *reversed_map.get(id).unwrap();

                        for operation in operations.iter() {
                            raw_pos = operation.apply(raw_pos);
                        }

                        tuple_minus(*pos, raw_pos)
                    })
                };

                let mut last_offset = offsets.next().unwrap();
                for offset in offsets {
                    if offset != last_offset {
                        continue 'try_operations;
                    }
                    last_offset = offset;
                }

                // all have the same offset;
                operations.push(Operation::Translate(last_offset.0, last_offset.1));

                return operations;
            }

            unreachable!()
        }

        let adjustment_operations = find_adjustment_operations(&position_pins, &reversed_map);

        let goal_raw_position = reversed_map.get(&2026).unwrap().clone();
        let mapped_goal_position =
            Operation::apply_ordered(&adjustment_operations, goal_raw_position);

        Some(mapped_goal_position.0 * 100 + mapped_goal_position.1)
    }
}

#[cfg(test)]
mod tests {
    use crate::days::day06::Day;

    #[test]
    fn parse() {
        [
            ("1-2,3,4", 1, vec![2, 3, 4]),
            ("1-2", 1, vec![2]),
            ("10-11", 10, vec![11]),
            ("10-11,12", 10, vec![11, 12]),
        ]
        .iter()
        .for_each(|(input, expect_left, expect_right)| {
            let result = Day::parse(input);
            let result = &result[0];
            assert_eq!(expect_left, &result.left, "{}", input);
            assert_eq!(expect_right, &Vec::from(result.right.clone()), "{}", input);
        });
    }
}
