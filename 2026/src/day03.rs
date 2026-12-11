use crate::coordinate::Coordinate;
use crate::grid::Grid;
use std::collections::{BTreeSet, HashSet};

pub fn part_01(lines: Vec<String>) -> i32 {
    let map: Vec<Vec<char>> = lines.iter().map(|line| line.chars().collect()).collect();
    let grid = Grid::new(map);
    count_squares(&grid)
}

pub fn count_squares(grid: &Grid<char>) -> i32 {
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

        if grid.at_coordinate(bl) == Some('#') && grid.at_coordinate(br) == Some('#') {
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
            if grid.at(tree.row, c) == Some('#') {
                evaluate_trees_to_right_bottom(&tree, c);
            }
        }
    }

    squares.len() as i32
}

fn find_trees(grid: &Grid<char>) -> Vec<Coordinate> {
    let mut trees: Vec<Coordinate> = Vec::new();
    for row in 0..grid.rows {
        for col in 0..grid.cols {
            if grid.at(row, col) == Some('#') {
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

pub fn count_rotated_squares(grid: &Grid<char>) -> i32 {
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

            if grid.at_coordinate(bl) == Some('#') && grid.at_coordinate(br) == Some('#') {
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

    fn grid(lines: &[&str]) -> Grid<char> {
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
