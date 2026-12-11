use crate::coordinate::Coordinate;
use crate::grid::Grid;
use std::fmt::{Debug, Display, Formatter};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Tile {
    character: char,
    base_cost: i32,
    can_connect_top: bool,
    can_connect_right: bool,
    can_connect_bottom: bool,
    can_connect_left: bool,
}

impl Display for Tile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.character)
    }
}

const OBSTRUCTION: Tile = Tile {
    character: '#',
    base_cost: 0,
    can_connect_top: false,
    can_connect_right: false,
    can_connect_bottom: false,
    can_connect_left: false,
};

const DAMAGED_TRACE: Tile = Tile {
    character: '.',
    base_cost: 0,
    can_connect_top: true,
    can_connect_right: true,
    can_connect_bottom: true,
    can_connect_left: true,
};

const VERTICAL_TRACE: Tile = Tile {
    character: '|',
    base_cost: 2,
    can_connect_top: true,
    can_connect_right: false,
    can_connect_bottom: true,
    can_connect_left: false,
};

const HORIZONTAL_TRACE: Tile = Tile {
    character: '-',
    base_cost: 3,
    can_connect_top: false,
    can_connect_right: true,
    can_connect_bottom: false,
    can_connect_left: true,
};

const CORNER_F: Tile = Tile {
    character: 'F',
    base_cost: 5,
    can_connect_top: false,
    can_connect_right: true,
    can_connect_bottom: true,
    can_connect_left: false,
};

const CORNER_7: Tile = Tile {
    character: '7',
    base_cost: 7,
    can_connect_top: false,
    can_connect_right: false,
    can_connect_bottom: true,
    can_connect_left: true,
};

const CORNER_L: Tile = Tile {
    character: 'L',
    base_cost: 11,
    can_connect_top: true,
    can_connect_right: true,
    can_connect_bottom: false,
    can_connect_left: false,
};

const CORNER_J: Tile = Tile {
    character: 'J',
    base_cost: 13,
    can_connect_top: true,
    can_connect_right: false,
    can_connect_bottom: false,
    can_connect_left: true,
};

pub fn parse_tile(character: char) -> Tile {
    match character {
        '#' => OBSTRUCTION,
        '.' => DAMAGED_TRACE,
        '|' => VERTICAL_TRACE,
        '-' => HORIZONTAL_TRACE,
        'F' => CORNER_F,
        '7' => CORNER_7,
        'L' => CORNER_L,
        'J' => CORNER_J,
        _ => panic!("Unexpected character {character}"),
    }
}

pub fn part_01(lines: &[String]) -> usize {
    let tiles: Vec<Vec<Tile>> = lines
        .iter()
        .map(|s| s.chars().map(parse_tile).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let mut grid = Grid::new(tiles);
    let mut found_new = true;

    while found_new {
        found_new = false;
        for row in 0..grid.rows {
            for col in 0..grid.cols {
                let coordinate = Coordinate { row, col };
                if let Some(found) = deduce_next(&grid, coordinate) {
                    grid.store(found, coordinate);
                    found_new = true;
                }
            }
        }
    }
    print(&grid);
    calculate_costs(&grid)
}

pub fn deduce_next(grid: &Grid<Tile>, coordinate: Coordinate) -> Option<Tile> {
    let me = grid.at_coordinate(coordinate)?;
    if me != DAMAGED_TRACE {
        return None;
    }

    let above = grid
        .at(coordinate.row - 1, coordinate.col)
        .unwrap_or(OBSTRUCTION);
    let c_above = above.can_connect_bottom;

    let right = grid
        .at(coordinate.row, coordinate.col + 1)
        .unwrap_or(OBSTRUCTION);
    let c_right = right.can_connect_left;

    let below = grid
        .at(coordinate.row + 1, coordinate.col)
        .unwrap_or(OBSTRUCTION);
    let c_below = below.can_connect_top;

    let left = grid
        .at(coordinate.row, coordinate.col - 1)
        .unwrap_or(OBSTRUCTION);
    let c_left = left.can_connect_right;

    let some = match (c_above, c_right, c_below, c_left) {
        (true, true, false, false) => Some(CORNER_L),
        (true, false, true, false) => Some(VERTICAL_TRACE),
        (true, false, false, true) => Some(CORNER_J),
        (false, true, true, false) => Some(CORNER_F),
        (false, true, false, true) => Some(HORIZONTAL_TRACE),
        (false, false, true, true) => Some(CORNER_7),
        _ => None,
    };

    if let Some(some) = some {
        return Some(some);
    }

    if c_above && c_right && above != DAMAGED_TRACE && right != DAMAGED_TRACE {
        return Some(CORNER_L);
    }

    if c_right && c_below && right != DAMAGED_TRACE && below != DAMAGED_TRACE {
        return Some(CORNER_F);
    }

    if c_below && c_left && below != DAMAGED_TRACE && left != DAMAGED_TRACE {
        return Some(CORNER_7);
    }

    if c_left && c_above && left != DAMAGED_TRACE && above != DAMAGED_TRACE {
        return Some(CORNER_J);
    }

    if c_left && c_right && left != DAMAGED_TRACE && right != DAMAGED_TRACE {
        return Some(HORIZONTAL_TRACE);
    }

    if c_above && c_below && above != DAMAGED_TRACE && below != DAMAGED_TRACE {
        return Some(VERTICAL_TRACE);
    }

    None
}

pub fn calculate_costs(grid: &Grid<Tile>) -> usize {
    let mut result: usize = 0;
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            let coordinate = Coordinate { row, col };
            if let Some(tile) = grid.at_coordinate(coordinate) {
                result += (tile.base_cost * (1 + row + (col * 1000))) as usize
            };
        }
    }
    result
}

pub fn print(grid: &Grid<Tile>) {
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            print!("{}", grid.at(row, col).unwrap());
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    fn example() -> Vec<String> {
        #[rustfmt::skip]
        let lines = [
            "...#..",
            "......",
            "F...F.",
            "L..7..",
            "......",
            "...#..",
        ]
        .iter()
            .map(|&s| s.chars().collect())
            .collect::<Vec<_>>();
        lines
    }

    #[test]
    fn deduce_next_corners() {
        #[rustfmt::skip]
        let lines = [
            "...",
            "...",
            "...",
        ]
        .iter()
            .map(|&s| s.chars().map(parse_tile).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let grid = Grid::new(lines);
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 0, col: 0 }),
            Some(CORNER_F)
        );
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 0, col: 2 }),
            Some(CORNER_7)
        );
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 2, col: 0 }),
            Some(CORNER_L)
        );
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 2, col: 2 }),
            Some(CORNER_J)
        );
    }

    #[test]
    fn deduce_next_corners_complex() {
        #[rustfmt::skip]
        let lines = [
            "..L",
            "...",
            "7..",
        ]
        .iter()
            .map(|&s| s.chars().map(parse_tile).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let grid = Grid::new(lines);
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 0, col: 1 }),
            Some(CORNER_7)
        );
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 1, col: 2 }),
            Some(CORNER_7)
        );
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 1, col: 0 }),
            Some(CORNER_L)
        );
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 2, col: 1 }),
            Some(CORNER_L)
        );
    }

    #[test]
    fn deduce_next_vertical_horizontal_traces() {
        #[rustfmt::skip]
        let lines = [
            "F.7",
            "...",
            "L.J",
        ]
        .iter()
            .map(|&s| s.chars().map(parse_tile).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let grid = Grid::new(lines);
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 1, col: 0 }),
            Some(VERTICAL_TRACE),
        );
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 1, col: 2 }),
            Some(VERTICAL_TRACE)
        );
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 0, col: 1 }),
            Some(HORIZONTAL_TRACE)
        );
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 2, col: 1 }),
            Some(HORIZONTAL_TRACE)
        );
        assert_eq!(deduce_next(&grid, Coordinate { row: 1, col: 1 }), None);
    }

    #[test]
    fn deduce_next_cases() {
        #[rustfmt::skip]
        let lines = [
            "F..",
            "JL.",
        ]
        .iter()
            .map(|&s| s.chars().map(parse_tile).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let grid = Grid::new(lines);
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 0, col: 1 }),
            Some(CORNER_7),
        );
    }

    #[test]
    fn deduce_next_cases_2() {
        #[rustfmt::skip]
        let lines = [
            "|.J",
            "J.#",
            "FJF",
        ]
        .iter()
            .map(|&s| s.chars().map(parse_tile).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let grid = Grid::new(lines);
        assert_eq!(
            deduce_next(&grid, Coordinate { row: 1, col: 1 }),
            Some(VERTICAL_TRACE),
        );
    }

    #[test]
    fn calculate_costs_simple_works() {
        #[rustfmt::skip]
        let lines: Vec<Vec<Tile>> = [
            "F-7",
            "|#|",
            "L-J",
        ]
        .iter()
            .map(|&s| s.chars().map(parse_tile).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let grid = Grid::new(lines);
        assert_eq!(calculate_costs(&grid), 50104)
    }

    #[test]
    fn calculate_costs_complex_works() {
        #[rustfmt::skip]
        let lines = [
            "F7F-.....7",
            "|||F..|L..",
            "..||FJL-..",
            "...LJF-..J",
            "L..7#L..-7",
            "F..JF-.F7|",
            "|F7#L..|||",
            "|||F...JLJ",
            "||||..---7",
            "LJLJL----J",
        ]
        .iter()
           .map(|&s| s.chars().map(parse_tile).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let grid = Grid::new(lines);
        assert_eq!(calculate_costs(&grid), 1853455)
    }

    #[test]
    fn solve_example() {
        let lines = example();
        assert_eq!(part_01(&lines), 290521)
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day09.txt";
        let manual = files::parse_lines_from(file);

        assert_eq!(part_01(&manual), 7959231106)
    }
}
