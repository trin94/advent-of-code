use crate::coordinate::Coordinate;
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Resolver {
    target: String,
    rule: Rule,
}

#[derive(Debug, PartialEq)]
enum Rule {
    Given(Coordinate),
    Offset { from: String, delta: Coordinate },
    Midpoint { a: String, b: String },
    Mirror { point: String, center: String },
}

impl Rule {
    fn resolve(&self, known: &HashMap<&String, Coordinate>) -> Option<Coordinate> {
        match self {
            Rule::Given(c) => Some(*c),

            Rule::Offset { from, delta } => {
                let c = *known.get(from)?;
                Some(
                    c + Coordinate {
                        row: delta.row,
                        col: delta.col,
                    },
                )
            }

            Rule::Midpoint { a, b } => {
                let a = known.get(a)?;
                let b = known.get(b)?;
                let col = (a.col + b.col) / 2;
                let row = (a.row + b.row) / 2;
                Some(Coordinate { col, row })
            }

            Rule::Mirror {
                point: a,
                center: b,
            } => {
                let a = known.get(a)?;
                let b = known.get(b)?;
                let delta = *b - *a;
                let delta_col = delta.col;
                let delta_row = delta.row;
                Some(Coordinate {
                    col: a.col + 2 * delta_col,
                    row: a.row + 2 * delta_row,
                })
            }
        }
    }
}

fn parse_resolvers(line: &str) -> Vec<Resolver> {
    let mut split = line.split_whitespace();
    let coordinate_id = String::from(split.next().unwrap());

    split.next();

    let position_2 = split.next().unwrap();
    let position_3 = split.next().unwrap();

    if position_2 == "at" {
        let coordinate = Coordinate::from_str(position_3).unwrap();
        let resolver = Resolver {
            target: coordinate_id,
            rule: Rule::Given(coordinate),
        };
        return vec![resolver];
    }

    if position_2 == "between" {
        split.next();
        let position_5 = split.next().unwrap();
        let a = String::from(position_3);
        let b = String::from(position_5);
        return vec![
            Resolver {
                target: coordinate_id.clone(),
                rule: Rule::Midpoint {
                    a: a.clone(),
                    b: b.clone(),
                },
            },
            Resolver {
                target: a.clone(),
                rule: Rule::Mirror {
                    point: b.clone(),
                    center: coordinate_id.clone(),
                },
            },
            Resolver {
                target: b,
                rule: Rule::Mirror {
                    point: a,
                    center: coordinate_id,
                },
            },
        ];
    }

    let position_4 = split.next().unwrap();
    let position_4 = position_4.to_string();

    let (delta_x, delta_y) = position_2.split_once(",").unwrap();
    let delta_x = delta_x.parse::<i32>().unwrap();
    let delta_y = delta_y.parse::<i32>().unwrap();

    vec![
        Resolver {
            target: coordinate_id.clone(),
            rule: Rule::Offset {
                from: position_4.clone(),
                delta: Coordinate {
                    col: delta_x,
                    row: delta_y,
                },
            },
        },
        Resolver {
            target: position_4,
            rule: Rule::Offset {
                from: coordinate_id,
                delta: Coordinate {
                    col: -delta_x,
                    row: -delta_y,
                },
            },
        },
    ]
}

pub fn part_01(lines: &[String]) -> String {
    let resolvers = lines
        .iter()
        .flat_map(|line| parse_resolvers(line))
        .collect::<Vec<_>>();

    let mut grouped_resolvers: HashMap<&String, Vec<&Rule>> = group_resolvers(&resolvers);
    let mut resolved: HashMap<&String, Coordinate> = HashMap::new();

    loop {
        let mut found: Vec<&String> = Vec::new();

        for (target, resolvers) in &grouped_resolvers {
            if resolved.contains_key(target) {
                continue;
            }
            for resolver in resolvers {
                if let Some(value) = resolver.resolve(&resolved) {
                    resolved.insert(target, value);
                    found.push(target);
                    break;
                };
            }
        }
        if found.is_empty() {
            break;
        }
        for target in found {
            grouped_resolvers.remove(target);
        }
    }

    let shovel = resolved.get(&"SHOVEL".to_string()).unwrap();
    format!("{},{}", shovel.col, shovel.row)
}

fn group_resolvers(resolvers: &Vec<Resolver>) -> HashMap<&String, Vec<&Rule>> {
    let mut result: HashMap<&String, Vec<&Rule>> = HashMap::new();
    for resolver in resolvers {
        let x = result.entry(&resolver.target).or_default();
        x.push(&resolver.rule);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    #[test]
    fn resolver_rule_given() {
        let line = "A is at 5,15";
        let actual = parse_resolvers(line);
        assert_eq!(
            actual,
            vec![Resolver {
                target: String::from("A"),
                rule: Rule::Given(Coordinate { col: 5, row: 15 }),
            }]
        )
    }

    #[test]
    fn resolver_rule_offset() {
        let line = "G is +1,-1 from H";
        let actual = parse_resolvers(line);
        assert_eq!(
            actual,
            vec![
                Resolver {
                    target: String::from("G"),
                    rule: Rule::Offset {
                        from: String::from("H"),
                        delta: Coordinate { col: 1, row: -1 }
                    },
                },
                Resolver {
                    target: String::from("H"),
                    rule: Rule::Offset {
                        from: String::from("G"),
                        delta: Coordinate { col: -1, row: 1 }
                    },
                }
            ]
        )
    }

    #[test]
    fn resolver_rule_between() {
        let line = "D is between E and B";
        let actual = parse_resolvers(line);
        assert_eq!(
            actual,
            vec![
                Resolver {
                    target: String::from("D"),
                    rule: Rule::Midpoint {
                        a: String::from("E"),
                        b: String::from("B"),
                    },
                },
                Resolver {
                    target: String::from("E"),
                    rule: Rule::Mirror {
                        point: String::from("B"),
                        center: String::from("D")
                    }
                },
                Resolver {
                    target: String::from("B"),
                    rule: Rule::Mirror {
                        point: String::from("E"),
                        center: String::from("D")
                    }
                }
            ]
        )
    }

    #[test]
    fn solve_example_part1() {
        let manual = [
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        ]
        .iter()
        .map(|&s| s.to_string())
        .collect::<Vec<_>>();
        assert_eq!(part_01(&manual), "10185,13797")
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day07.txt";
        let manual = files::parse_lines_from(file);

        assert_eq!(part_01(&manual), "11063,10112")
    }
}
