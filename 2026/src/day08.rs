pub fn part_01(lines: &[String]) -> String {
    let (seed, start, length) = parse_input(lines);
    find_password_smart(&seed, start, length)
}

fn parse_input(lines: &[String]) -> (String, usize, usize) {
    let (_, seed) = &lines[0].split_once(' ').unwrap();

    let start = &lines[1].split_whitespace().next_back().unwrap();
    let start = start.parse::<usize>().unwrap();

    let length = &lines[2].split_whitespace().next_back().unwrap();
    let length = length.parse::<usize>().unwrap();

    (String::from(*seed), start, length)
}

pub fn part_02(lines: &[String]) -> String {
    let (seed, start, length) = parse_input(lines);
    find_password_smart(&seed, start + 100000000000000, length)
}

pub fn find_password_smart(seed: &str, password_start: usize, password_length: usize) -> String {
    let length = seed.len();
    let mut result = String::with_capacity(password_length);
    for i in password_start..(password_start + password_length) {
        let mut block_start = i;
        let source = loop {
            let (steps, start) = find_block(length, block_start);
            let offset = block_start - start;
            let source = (2 * steps - 1) - offset;
            if source <= length {
                break source;
            }
            block_start = source;
        };
        result.push(seed.as_bytes()[source - 1] as char);
    }
    result
}

fn find_block(length: usize, start: usize) -> (usize, usize) {
    let mut steps = 0;
    let mut end = length;
    while end < start {
        steps += 1;
        end += steps;
    }
    let start = end - steps + 1;
    (steps, start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    #[test]
    fn find_password_example() {
        let seed = "abcde";
        let start = 60;
        let length = 8;
        assert_eq!(find_password_smart(seed, start, length), "dceacbed");
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day08.txt";
        let manual = files::parse_lines_from(file);

        assert_eq!(part_01(&manual), "ngtrwmtgjwmkktrw")
    }

    #[test]
    fn find_block_finds_the_block() {
        assert_eq!(find_block(5, 6), (1, 6));
        assert_eq!(find_block(5, 10), (3, 9));
        assert_eq!(find_block(5, 60), (10, 51));
        assert_eq!(find_block(5, 61), (11, 61));
    }

    #[test]
    fn find_password_example_part2() {
        let seed = "abcde";
        let start = 100000000000060;
        let length = 8;
        assert_eq!(find_password_smart(seed, start, length), "edebcaac")
    }

    #[test]
    fn solve_part_2() {
        let file = "resources/day08.txt";
        let manual = files::parse_lines_from(file);

        assert_eq!(part_02(&manual), "ggmkngjwrtkngjmw")
    }
}
