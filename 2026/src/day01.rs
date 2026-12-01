use std::collections::{HashMap, HashSet};

fn part_01(numbers: &Vec<i32>) -> i32 {
    find_most_common_ids(numbers)
        .into_iter()
        .fold(1, |acc, number| acc * number)
}

fn part_02(numbers: &Vec<i32>) -> i32 {
    find_least_common_ids(numbers)
        .into_iter()
        .fold(1, |acc, number| acc * number)
}

fn find_most_common_ids(numbers: &Vec<i32>) -> HashSet<i32> {
    let mut values = count_numbers(numbers);
    values.sort_by(|a, b| b.1.cmp(&a.1));
    let values = values.into_iter().take(3).map(|v| *v.0).collect::<Vec<_>>();
    HashSet::from_iter(values)
}

fn count_numbers(numbers: &Vec<i32>) -> Vec<(&i32, i32)> {
    let mut collector = HashMap::new();
    for number in numbers {
        if collector.contains_key(&number) {
            collector.entry(number).and_modify(|c| *c += 1);
        } else {
            collector.insert(number, 1);
        }
        collector.entry(number).or_insert(0);
    }
    collector.into_iter().collect::<Vec<_>>()
}

fn find_least_common_ids(numbers: &Vec<i32>) -> HashSet<i32> {
    let mut values = count_numbers(numbers);
    values.sort_by(|a, b| a.1.cmp(&b.1));
    let values = values.into_iter().take(3).map(|v| *v.0).collect::<Vec<_>>();
    HashSet::from_iter(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;
    use std::collections::HashSet;

    #[test]
    fn solve_part_1_example() {
        let sample = Vec::from_iter([
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]);
        assert_eq!(
            find_most_common_ids(&sample),
            HashSet::from_iter(vec![76, 57, 43])
        );
        assert_eq!(part_01(&sample), 186276)
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day01.txt";
        let numbers = files::parse_lines_from(file);
        let mut number_refs = Vec::new();
        for line in numbers {
            let i = line.parse::<i32>().unwrap();
            number_refs.push(i);
        }
        assert_eq!(part_01(&number_refs), 43206436)
    }

    #[test]
    fn solve_part_2_example() {
        let sample = Vec::from_iter([
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]);
        assert_eq!(
            find_least_common_ids(&sample),
            HashSet::from_iter(vec![45, 78, 55])
        );
        assert_eq!(part_02(&sample), 193050)
    }

    #[test]
    fn solve_part_2() {
        let file = "resources/day01.txt";
        let numbers = files::parse_lines_from(file);
        let mut number_refs = Vec::new();
        for line in numbers {
            let i = line.parse::<i32>().unwrap();
            number_refs.push(i);
        }
        assert_eq!(part_02(&number_refs), 69086280)
    }
}
