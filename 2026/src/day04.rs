pub fn part_01(barcodes: &[String]) -> usize {
    let mut sum = 0;
    for barcode in barcodes {
        let vec = barcode.chars().collect::<Vec<char>>();
        sum += minimal_instructions(&vec);
    }
    sum
}

fn minimal_instructions(barcode: &[char]) -> usize {
    for period in 1..=barcode.len() {
        if fits_repeatedly(period, barcode) {
            return period;
        }
    }
    0
}

fn fits_repeatedly(period: usize, barcode: &[char]) -> bool {
    for offset in 0..period {
        let mut slot = None;
        for character in barcode.iter().skip(offset).step_by(period) {
            if character == &'?' {
                continue;
            }
            match slot {
                Some(existing) if existing == character => {}
                Some(_) => return false,
                None => slot = Some(character),
            }
        }
    }
    true
}

pub fn part_02(barcodes: &[String]) -> usize {
    let string = barcodes.concat();
    let barcode: Vec<char> = string.chars().collect();
    minimal_instructions(&barcode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    #[test]
    fn minimal_instructions_check() {
        assert_eq!(minimal_instructions(&[]), 0);

        let barcode = "???".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 1);

        let barcode = "??b?????".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 1);

        let barcode = "rgbrgbrgbr".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 3);

        let barcode = "?rv".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 2);

        let barcode = "o??v???y".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 5);

        let barcode = "??bg?v??".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 4);

        let barcode = "??yr".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 2);

        let barcode = "???bgr".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 3);

        let barcode = "?b?".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 1);

        let barcode = "b??or?".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 5);

        let barcode = "y???y".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 1);

        let barcode = "???g??g".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 1);

        let barcode = "?yb??r?".chars().collect::<Vec<_>>();
        assert_eq!(minimal_instructions(&barcode), 5);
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
        .collect::<Vec<_>>();
        assert_eq!(part_01(&lines), 16)
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day04.txt";
        let lines = files::parse_lines_from(file);

        assert_eq!(part_01(&lines), 8027)
    }

    #[test]
    fn solve_part_2() {
        let file = "resources/day04.txt";
        let lines = files::parse_lines_from(file);

        assert_eq!(part_02(&lines), 1696)
    }
}
