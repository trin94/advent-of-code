use crate::coordinate::Coordinate;
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;

#[derive(Clone)]
pub struct Grid<T> {
    grid: Vec<Vec<T>>,
    pub(crate) rows: i32,
    pub(crate) cols: i32,
}

impl<T: Copy> Grid<T> {
    pub fn new(lines: Vec<Vec<T>>) -> Self {
        let rows = lines.len() as i32;
        let cols = lines[0].len() as i32;
        Self {
            grid: lines,
            rows,
            cols,
        }
    }

    pub fn at(&self, row: i32, col: i32) -> Option<T> {
        if !self.in_bounds(row, col) {
            return None;
        }
        Some(self.grid[row as usize][col as usize])
    }

    pub fn at_coordinate(&self, coordinate: Coordinate) -> Option<T> {
        self.at(coordinate.row, coordinate.col)
    }

    pub fn store(&mut self, element: T, at: Coordinate) {
        if !self.in_bounds(at.row, at.col) {
            panic!("Coordinate is out of bounds {:?}", at);
        }
        self.grid[at.row as usize][at.col as usize] = element;
    }

    fn in_bounds(&self, row: i32, col: i32) -> bool {
        row >= 0 && col >= 0 && row < self.rows && col < self.cols
    }
}

#[derive(Debug)]
pub struct SparseGrid<E> {
    coordinate_to_element: HashMap<Coordinate, E>,
    element_to_coordinate: HashMap<E, Coordinate>,
}

impl<E> SparseGrid<E>
where
    E: Eq + Hash + Display + Copy,
{
    pub fn new() -> Self {
        Self {
            coordinate_to_element: HashMap::new(),
            element_to_coordinate: HashMap::new(),
        }
    }

    pub fn contains(&self, element: &E) -> bool {
        self.element_to_coordinate.contains_key(element)
    }

    pub fn store(&mut self, element: E, at: Coordinate) {
        if self.element_to_coordinate.contains_key(&element)
            || self.coordinate_to_element.contains_key(&at)
        {
            panic!("Element {} is already stored at {:?}", element, at)
        }
        self.element_to_coordinate.insert(element, at);
        self.coordinate_to_element.insert(at, element);
    }

    pub fn element_at(&self, coordinate: Coordinate) -> Option<&E> {
        self.coordinate_to_element.get(&coordinate)
    }

    pub fn coordinate_of(&self, element: &E) -> Option<Coordinate> {
        self.element_to_coordinate.get(element).copied()
    }
}

impl<E> Default for SparseGrid<E>
where
    E: Eq + Hash + Display + Copy,
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_is_none_outside_the_grid() {
        let grid = Grid::new(vec![vec![1, 2], vec![3, 4]]);
        assert_eq!(grid.at(1, 0), Some(3));
        assert_eq!(grid.at(-1, 0), None);
        assert_eq!(grid.at(0, 2), None);
    }

    #[test]
    fn store_replaces_the_element() {
        let mut grid = Grid::new(vec![vec!['.', '.'], vec!['.', '.']]);
        let at = Coordinate { row: 1, col: 0 };
        grid.store('F', at);
        assert_eq!(grid.at_coordinate(at), Some('F'));
        assert_eq!(grid.at(0, 0), Some('.'));
    }
}
