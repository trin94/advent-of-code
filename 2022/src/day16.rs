use std::cmp::max;
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Debug)]
pub struct Valve {
    flow_rate: usize,
    tunnels: HashSet<String>,
}

fn solve_part1(layout: &[String]) -> i32 {
    let valves = parse_valves(layout);

    let mut cache: HashMap<String, i32> = HashMap::new();

    fn explore(
        time_remaining: i32,
        current_valve: &String,
        opened_valves: &BTreeSet<String>,
        cache: &mut HashMap<String, i32>,
        valves: &HashMap<String, Valve>,
    ) -> i32 {
        if time_remaining == 0 {
            return 0;
        }
        let key = format!("{current_valve}-{time_remaining}-{:?}", opened_valves);
        if let Some(valves) = cache.get(&key) {
            return *valves;
        }

        let current = valves.get(current_valve).unwrap();
        let tunnels = &current.tunnels.clone();
        let mut max_flow = 0;

        if current.flow_rate != 0 && !opened_valves.contains(current_valve) {
            let mut new_opened_valves = opened_valves.clone();
            new_opened_valves.insert(current_valve.clone());

            let pressure = current.flow_rate as i32 * (time_remaining - 1);
            if pressure != 0 {
                let new_flow = pressure
                    + explore(
                        time_remaining - 1,
                        &current_valve,
                        &new_opened_valves,
                        cache,
                        valves,
                    );
                max_flow = max(max_flow, new_flow);
            }
        }

        for neighbor in tunnels {
            max_flow = max(
                max_flow,
                explore(time_remaining - 1, neighbor, &opened_valves, cache, valves),
            )
        }

        cache.insert(key, max_flow);
        max_flow
    }

    let time = 30;
    let start = String::from("AA");
    let opened = BTreeSet::new();

    explore(time, &start, &opened, &mut cache, &valves)
}

pub fn parse_valves(layout: &[String]) -> HashMap<String, Valve> {
    let mut result = HashMap::new();
    for valve in layout {
        let split = valve.split_whitespace().collect::<Vec<&str>>();
        let name = split[1];
        let flow_rate = split[4]
            .split("=")
            .nth(1)
            .unwrap()
            .trim_end_matches(";")
            .parse::<usize>()
            .unwrap();
        let tunnels = split
            .iter()
            .skip(9)
            .map(|n| n.trim_end_matches(","))
            .map(String::from)
            .collect::<HashSet<_>>();
        result.insert(name.to_string(), Valve { flow_rate, tunnels });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    fn sample() -> Vec<String> {
        vec![
            "Valve AA has flow rate=0; tunnels lead to valves DD, II, BB",
            "Valve BB has flow rate=13; tunnels lead to valves CC, AA",
            "Valve CC has flow rate=2; tunnels lead to valves DD, BB",
            "Valve DD has flow rate=20; tunnels lead to valves CC, AA, EE",
            "Valve EE has flow rate=3; tunnels lead to valves FF, DD",
            "Valve FF has flow rate=0; tunnels lead to valves EE, GG",
            "Valve GG has flow rate=0; tunnels lead to valves FF, HH",
            "Valve HH has flow rate=22; tunnel leads to valve GG",
            "Valve II has flow rate=0; tunnels lead to valves AA, JJ",
            "Valve JJ has flow rate=21; tunnel leads to valve II",
        ]
        .iter()
        .map(|&s| s.to_string())
        .collect::<Vec<_>>()
    }

    #[test]
    fn solve_part1_example() {
        let layout = sample();
        assert_eq!(solve_part1(&layout), 1651);
    }

    #[test]
    fn solve_part1_for_real() {
        let file = "resources/day16.txt";
        let layout = files::parse_lines_from(file);
        assert_eq!(solve_part1(&layout), 1647);
    }
}
