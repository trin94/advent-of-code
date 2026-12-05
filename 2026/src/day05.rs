use std::collections::HashSet;

#[derive(Debug, PartialEq)]
pub enum Operation {
    Append(i32),        // [A]
    Multiply(i32),      // [*A]
    Divide(i32),        // [/A]
    Replaces(i32, i32), // [A->B]
    Octal,              // [oct]
    Backspace,          // [bksp]
}

impl Operation {
    pub fn apply_to(&self, number: i32) -> i32 {
        match self {
            Operation::Append(factor) => apply_append(number, *factor),
            Operation::Multiply(factor) => apply_multiply(number, *factor),
            Operation::Divide(factor) => apply_divide(number, *factor),
            Operation::Replaces(find, replace) => apply_replace(number, *find, *replace),
            Operation::Octal => apply_octal(number),
            Operation::Backspace => apply_backspace(number),
        }
    }
}

pub fn apply_append(displayed: i32, operation_value: i32) -> i32 {
    if displayed == 0 {
        return operation_value;
    }
    let as_str = format!("{displayed}{operation_value}");
    as_str.parse::<i32>().unwrap()
}

pub fn apply_multiply(displayed: i32, operation_value: i32) -> i32 {
    displayed * operation_value
}

pub fn apply_divide(displayed: i32, operation_value: i32) -> i32 {
    displayed / operation_value
}

pub fn apply_replace(mut displayed: i32, find: i32, replace: i32) -> i32 {
    if displayed == 0 {
        return replace;
    }
    let (mut out, mut place) = (0, 1);
    loop {
        let d = displayed % 10;
        out += if d == find { replace } else { d } * place;
        displayed /= 10;
        place *= 10;
        if displayed == 0 {
            break out;
        }
    }
}

pub fn apply_octal(mut displayed: i32) -> i32 {
    let (mut out, mut place) = (0, 1);
    loop {
        let digit = displayed % 8;
        displayed /= 8;
        out += digit * place;
        if displayed == 0 {
            break out;
        }
        place *= 10;
    }
}

pub fn apply_backspace(displayed: i32) -> i32 {
    if displayed < 10 {
        return 0;
    }
    displayed / 10
}

pub fn part_01(microwave: &str) -> i32 {
    let microwave = microwave
        .split_whitespace()
        .map(parse_operation)
        .collect::<Vec<_>>();

    let mut possible_numbers = HashSet::new();

    for i in 0..microwave.len() {
        let op1 = microwave.get(i).unwrap();
        for j in 0..microwave.len() {
            let op2 = microwave.get(j).unwrap();
            for k in 0..microwave.len() {
                let op3 = microwave.get(k).unwrap();
                let number = op1.apply_to(0);
                let number = op2.apply_to(number);
                let number = op3.apply_to(number);
                possible_numbers.insert(number);
            }
        }
    }
    possible_numbers.iter().sum()
}

pub fn parse_operation(s: &str) -> Operation {
    match s {
        "[oct]" => return Operation::Octal,
        "[bksp]" => return Operation::Backspace,
        _ => {}
    }

    let s = s.strip_prefix("[").unwrap().strip_suffix("]").unwrap();

    if s.starts_with("*") {
        let s = s.strip_prefix("*").unwrap();
        Operation::Multiply(s.parse().unwrap())
    } else if s.starts_with("/") {
        let s = s.strip_prefix("/").unwrap();
        Operation::Divide(s.parse().unwrap())
    } else if s.contains("->") {
        let (find, replace) = s.split_once("->").unwrap();
        Operation::Replaces(find.parse().unwrap(), replace.parse().unwrap())
    } else {
        Operation::Append(s.parse::<i32>().unwrap())
    }
}

pub fn part_02(microwave: &str) -> i32 {
    let microwave = microwave
        .split_whitespace()
        .map(parse_operation)
        .collect::<Vec<_>>();

    let mut possible_numbers: HashSet<i32> = HashSet::new();

    for operation in &microwave {
        apply_operation(0, operation, &mut possible_numbers, &microwave);
    }

    possible_numbers.iter().sum()
}

fn apply_operation(
    number: i32,
    operation: &Operation,
    possible_numbers: &mut HashSet<i32>,
    microwave: &[Operation],
) -> bool {
    let new_number = operation.apply_to(number);
    if new_number > 9999 {
        return false;
    }
    if possible_numbers.contains(&new_number) {
        return false;
    }
    possible_numbers.insert(new_number);

    let mut found_new_number = false;
    for operation in microwave {
        found_new_number |= apply_operation(new_number, operation, possible_numbers, microwave);
    }

    found_new_number
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    #[test]
    fn append_samples() {
        assert_eq!(apply_append(0, 3), 3);
        assert_eq!(apply_append(3, 3), 33);
    }

    #[test]
    fn multiply_samples() {
        assert_eq!(apply_multiply(0, 11), 0);
        assert_eq!(apply_multiply(123, 11), 1353);
    }

    #[test]
    fn divides_samples() {
        assert_eq!(apply_divide(118, 7), 16);
        assert_eq!(apply_divide(16, 7), 2);
    }

    #[test]
    fn replace_samples() {
        assert_eq!(apply_replace(101, 1, 8), 808);
        assert_eq!(apply_replace(0, 1, 8), 8);
    }

    #[test]
    fn octal_samples() {
        assert_eq!(apply_octal(123), 173);
        assert_eq!(apply_octal(173), 255);
    }

    #[test]
    fn backspace_samples() {
        assert_eq!(apply_backspace(26), 2);
        assert_eq!(apply_backspace(2), 0);
    }

    #[test]
    fn parse_operation_samples() {
        assert_eq!(parse_operation("[9]"), Operation::Append(9));
        assert_eq!(parse_operation("[*9]"), Operation::Multiply(9));
        assert_eq!(parse_operation("[/2]"), Operation::Divide(2));
        assert_eq!(parse_operation("[1->9]"), Operation::Replaces(1, 9));
        assert_eq!(parse_operation("[oct]"), Operation::Octal);
        assert_eq!(parse_operation("[bksp]"), Operation::Backspace);
    }

    #[test]
    fn solve_example_part1() {
        let microwave = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let microwave = String::from(microwave);

        assert_eq!(part_01(&microwave), 4268)
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day05.txt";
        let microwave = files::parse_string_from(file).unwrap();

        assert_eq!(part_01(&microwave), 24395)
    }

    #[test]
    fn solve_example_part2() {
        let microwave = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let microwave = String::from(microwave);

        assert_eq!(part_02(&microwave), 35332647)
    }

    #[test]
    fn solve_part_2() {
        let file = "resources/day05.txt";
        let microwave = files::parse_string_from(file).unwrap();

        assert_eq!(part_02(&microwave), 41656435)
    }
}
