use std::cmp::max;
use std::collections::HashMap;

pub fn part_01(program: String) -> i32 {
    calculate_distance(program)
}

fn calculate_distance(program: String) -> i32 {
    let mut waypoint = 'r';
    let mut distance: i32 = 0;
    for next_instruction in program.chars() {
        if next_instruction == waypoint {
            distance += 1;
            waypoint = next_waypoint(waypoint);
        }
        while waypoint != next_instruction {
            distance += 1;
            waypoint = next_waypoint(waypoint);
        }
    }
    distance
}

fn next_waypoint(current: char) -> char {
    match current {
        'r' => 'o',
        'o' => 'y',
        'y' => 'g',
        'g' => 'b',
        'b' => 'v',
        'v' => 'r',
        _ => {
            panic!("Unexpected character in waypoint");
        }
    }
}

pub fn part_02(program: String) -> i32 {
    let mut waypoint = 'r';
    let mut program_counter = count_waypoints(program);
    let mut target_program = String::new();
    while program_counter.len() != 0 {
        let count = program_counter.remove(&waypoint).unwrap();
        let program_part = format!("{}", waypoint).repeat(count as usize);
        target_program.push_str(&program_part);
        waypoint = get_next_farthest(waypoint, &program_counter);
    }
    calculate_distance(target_program)
}

fn count_waypoints(program: String) -> HashMap<char, i32> {
    let mut counter = HashMap::new();
    for character in program.chars() {
        if let std::collections::hash_map::Entry::Vacant(e) = counter.entry(character) {
            e.insert(1);
        } else {
            counter.entry(character).and_modify(|e| *e += 1);
        }
    }
    counter
}

fn get_next_farthest(current: char, program_counter: &HashMap<char, i32>) -> char {
    let waypoints = "roygbvroygbv".chars().collect::<Vec<_>>();
    let mut max_distance = -1;
    for (x, _) in program_counter.iter() {
        let mut first = 0;
        let mut distance = 0;
        while waypoints.get(first).unwrap() != &current {
            first += 1;
        }
        let mut second = first + 1;
        while waypoints.get(second).unwrap() != x {
            second += 1;
            distance += 1;
        }
        max_distance = max(max_distance, distance)
    }
    let mut next = current;
    for _ in 0..=max_distance {
        next = next_waypoint(next)
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    #[test]
    fn solve_part_1_examples() {
        let program = "obbvb".to_string();
        assert_eq!(part_01(program), 16);

        let program = "roygbv".to_string();
        assert_eq!(part_01(program), 11);

        let program = "vbgyor".to_string();
        assert_eq!(part_01(program), 30);

        let program = "vvvvvv".to_string();
        assert_eq!(part_01(program), 35);
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day02.txt";
        let program = files::parse_string_from(file).unwrap().trim().to_string();
        assert_eq!(part_01(program), 3865)
    }

    #[test]
    fn solve_part_2_example() {
        let program = "rybryb".to_string();
        assert_eq!(part_02(program), 32);

        let program = "vrvbvg".to_string();
        assert_eq!(part_02(program), 33);

        let program = "groovyyoyo".to_string();
        assert_eq!(part_02(program), 55);

        let program = "roygbvroygbvroygbv".to_string();
        assert_eq!(part_02(program), 103);
    }

    #[test]
    fn solve_part_2() {
        let file = "resources/day02.txt";
        let program = files::parse_string_from(file).unwrap().trim().to_string();
        assert_eq!(part_02(program), 6271)
    }
}
