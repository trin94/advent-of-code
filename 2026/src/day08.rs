const PART_2_OFFSET: usize = 100_000_000_000_000;

pub fn part_01(lines: &[String]) -> String {
    let (seed, start, length) = parse_input(lines);
    find_password(&seed, start, length)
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
    find_password(&seed, start + PART_2_OFFSET, length)
}

pub fn find_password(seed: &str, password_start: usize, password_length: usize) -> String {
    let mut result = String::with_capacity(password_length);
    let seed_as_bytes = seed.as_bytes();
    let seed_len = seed.len();
    for i in password_start..(password_start + password_length) {
        let mut pos = i;
        while pos > seed_len {
            let (steps, start) = find_block(seed_len, pos);
            let offset = pos - start;
            pos = (2 * steps - 1) - offset;
        }
        result.push(seed_as_bytes[pos - 1] as char);
    }
    result
}

fn find_block(seed_len: usize, pos: usize) -> (usize, usize) {
    let k = pos - seed_len;
    let mut steps = (usize::isqrt(1 + 8 * k) - 1) / 2;
    if steps * (steps + 1) / 2 < k {
        steps += 1;
    }
    let end = seed_len + (steps * (steps + 1) / 2);
    let start = end - steps + 1;
    (steps, start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    #[test]
    fn find_block_works() {
        assert_eq!(find_block(5, 6), (1, 6));
        assert_eq!(find_block(5, 10), (3, 9));
        assert_eq!(find_block(5, 60), (10, 51));
        assert_eq!(find_block(5, 61), (11, 61));
    }

    #[test]
    fn find_password_works() {
        assert_eq!(find_password("abcde", 2, 3), "bcd");
        assert_eq!(find_password("abcde", 60, 8), "dceacbed");
        assert_eq!(find_password("abcde", PART_2_OFFSET + 60, 8), "edebcaac");
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day08.txt";
        let manual = files::parse_lines_from(file);

        assert_eq!(part_01(&manual), "ngtrwmtgjwmkktrw")
    }

    #[test]
    fn solve_part_2() {
        let file = "resources/day08.txt";
        let manual = files::parse_lines_from(file);

        assert_eq!(part_02(&manual), "ggmkngjwrtkngjmw")
    }
}
