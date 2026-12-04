pub fn part_01(barcodes: Vec<String>) -> i32 {
    let mut sum = 0;
    for barcode in barcodes {
        sum += minimal_instructions(barcode.chars().collect())
    }
    sum
}

fn minimal_instructions(barcode: Vec<char>) -> i32 {
    'next: for instructions in 1..=barcode.len() {
        let chunks: Vec<_> = barcode.chunks(instructions).collect();
        for instruction in 0..instructions {
            let mut slot = ' ';
            for chunk in &chunks {
                if instruction >= chunk.len() {
                    continue;
                }
                let possible = chunk[instruction];
                if possible == '?' || possible == slot {
                    continue;
                }
                if slot != ' ' {
                    continue 'next;
                }
                slot = possible;
            }
        }
        return instructions as i32;
    }
    barcode.len() as i32
}

pub fn part_02(barcodes: Vec<String>) -> i32 {
    let string = barcodes
        .iter()
        .map(|bc| bc.trim())
        .to_owned()
        .collect::<String>();
    let barcode: Vec<char> = string.chars().collect();
    minimal_instructions(barcode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    #[test]
    fn minimal_instructions_check() {
        let barcode = "???".chars().collect();
        assert_eq!(minimal_instructions(barcode), 1);

        let barcode = "??b?????".chars().collect();
        assert_eq!(minimal_instructions(barcode), 1);

        let barcode = "rgbrgbrgbr".chars().collect();
        assert_eq!(minimal_instructions(barcode), 3);

        let barcode = "?rv".chars().collect();
        assert_eq!(minimal_instructions(barcode), 2);

        let barcode = "o??v???y".chars().collect();
        assert_eq!(minimal_instructions(barcode), 5);

        let barcode = "??bg?v??".chars().collect();
        assert_eq!(minimal_instructions(barcode), 4);

        let barcode = "??yr".chars().collect();
        assert_eq!(minimal_instructions(barcode), 2);

        let barcode = "???bgr".chars().collect();
        assert_eq!(minimal_instructions(barcode), 3);

        let barcode = "?b?".chars().collect();
        assert_eq!(minimal_instructions(barcode), 1);

        let barcode = "b??or?".chars().collect();
        assert_eq!(minimal_instructions(barcode), 5);

        let barcode = "y???y".chars().collect();
        assert_eq!(minimal_instructions(barcode), 1);

        let barcode = "???g??g".chars().collect();
        assert_eq!(minimal_instructions(barcode), 1);

        let barcode = "?yb??r?".chars().collect();
        assert_eq!(minimal_instructions(barcode), 5);
    }

    #[test]
    fn solve_part_1_example() {
        #[rustfmt::skip]
        let lines = [
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ]
        .iter()
        .map(|&s| s.to_string())
        .collect();
        assert_eq!(part_01(lines), 16)
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day04.txt";
        let lines = files::parse_lines_from(file);

        assert_eq!(part_01(lines), 8027)
    }

    #[test]
    fn solve_part_2() {
        let file = "resources/day04.txt";
        let lines = files::parse_lines_from(file);

        assert_eq!(part_02(lines), 1696)
    }
}
