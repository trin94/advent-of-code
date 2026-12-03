use std::collections::{BTreeSet, HashSet};

pub struct Grid {
    grid: Vec<Vec<char>>,
    rows: i32,
    cols: i32,
}

#[derive(Eq, Hash, PartialEq, Ord, PartialOrd, Debug, Clone, Copy)]
pub struct Coordinate {
    row: i32,
    col: i32,
}

impl Grid {
    pub fn new(lines: Vec<Vec<char>>) -> Self {
        let rows = lines.len() as i32;
        let cols = lines[0].len() as i32;
        Self {
            grid: lines,
            rows,
            cols,
        }
    }

    pub fn char_at(&self, row: i32, col: i32) -> char {
        if row < 0 || col < 0 || col >= self.cols || row >= self.rows {
            return ' ';
        }
        self.grid[row as usize][col as usize]
    }

    pub fn char_at_coordinate(&self, coordinate: Coordinate) -> char {
        self.char_at(coordinate.row, coordinate.col)
    }
}

pub fn part_01(lines: Vec<String>) -> i32 {
    let map: Vec<Vec<char>> = lines.iter().map(|line| line.chars().collect()).collect();
    let grid = Grid::new(map);
    count_squares(&grid)
}

pub fn count_squares(grid: &Grid) -> i32 {
    let mut squares: HashSet<BTreeSet<Coordinate>> = HashSet::new();

    let trees = find_trees(grid);

    let mut evaluate_trees_to_right_bottom = |tree: &Coordinate, c: i32| {
        let distance = c - tree.col;

        let bottom_left_row = tree.row + distance;
        let bottom_left_col = tree.col;

        let bottom_right_row = tree.row + distance;
        let bottom_right_col = tree.col + distance;

        let bl = Coordinate {
            row: bottom_left_row,
            col: bottom_left_col,
        };

        let br = Coordinate {
            row: bottom_right_row,
            col: bottom_right_col,
        };

        if grid.char_at_coordinate(bl) == '#' && grid.char_at_coordinate(br) == '#' {
            let tr = Coordinate {
                row: tree.row,
                col: c,
            };
            let square = [*tree, tr, bl, br].into_iter().collect();
            squares.insert(square);
        }
    };

    for tree in trees {
        for c in tree.col + 1..grid.cols {
            if grid.char_at(tree.row, c) == '#' {
                evaluate_trees_to_right_bottom(&tree, c);
            }
        }
    }

    squares.len() as i32
}

fn find_trees(grid: &Grid) -> Vec<Coordinate> {
    let mut trees: Vec<Coordinate> = Vec::new();
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            if grid.char_at(row, col) == '#' {
                trees.push(Coordinate { row, col });
            }
        }
    }
    trees
}

pub fn part_02(lines: Vec<String>) -> i32 {
    let map: Vec<Vec<char>> = lines.iter().map(|line| line.chars().collect()).collect();
    let grid = Grid::new(map);
    count_rotated_squares(&grid)
}

pub fn count_rotated_squares(grid: &Grid) -> i32 {
    let mut squares: HashSet<BTreeSet<Coordinate>> = HashSet::new();

    let trees = find_trees(grid);

    for tree1 in &trees {
        for tree2 in &trees {
            if tree1 == tree2 {
                continue;
            }

            let delta_row = tree2.row - tree1.row;
            let delta_col = tree2.col - tree1.col;

            let bl = Coordinate {
                row: tree1.row - delta_col,
                col: tree1.col + delta_row,
            };
            let br = Coordinate {
                row: tree2.row - delta_col,
                col: tree2.col + delta_row,
            };

            if grid.char_at_coordinate(bl) == '#' && grid.char_at_coordinate(br) == '#' {
                let square = [*tree1, *tree2, bl, br].into_iter().collect();
                squares.insert(square);
            }
        }
    }
    squares.len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    fn grid(lines: &[&str]) -> Grid {
        let map = lines.iter().map(|line| line.chars().collect()).collect();
        Grid::new(map)
    }

    #[test]
    fn count_squares_samples() {
        let grid = grid(&[
            "#...#", //
            ".....", //
            ".....", //
            ".....", //
            "#...#", //
        ]);
        assert_eq!(count_squares(&grid), 1);

        let grid = tests::grid(&[
            ".#..#", //
            ".....", //
            ".....", //
            ".#..#", //
            ".....", //
        ]);
        assert_eq!(count_squares(&grid), 1);

        let grid = tests::grid(&[
            ".....", //
            ".....", //
            ".##..", //
            ".##..", //
            ".....", //
        ]);
        assert_eq!(count_squares(&grid), 1);

        let grid = tests::grid(&[
            "#.#.#", //
            ".....", //
            "#.#.#", //
            ".....", //
            "#.#.#", //
        ]);
        assert_eq!(count_squares(&grid), 5);
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day03.txt";
        let lines = files::parse_lines_from(file);
        assert_eq!(part_01(lines), 267)
    }

    #[test]
    fn count_rotated_squares_samples() {
        let grid = grid(&[
            "#...#", //
            ".....", //
            ".....", //
            ".....", //
            "#...#", //
        ]);
        assert_eq!(count_rotated_squares(&grid), 1);

        let grid = tests::grid(&[
            ".#...", //
            "....#", //
            ".....", //
            "#....", //
            "...#.", //
        ]);
        assert_eq!(count_rotated_squares(&grid), 1);

        let grid = tests::grid(&[
            "#.#.#", //
            ".....", //
            "#.#.#", //
            ".....", //
            "#.#.#", //
        ]);
        assert_eq!(count_rotated_squares(&grid), 6);
    }

    #[test]
    fn solve_part_2() {
        let file = "resources/day03.txt";
        let lines = files::parse_lines_from(file);
        assert_eq!(part_02(lines), 893)
    }
}
