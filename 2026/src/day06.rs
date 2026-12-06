use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::hash::Hash;
use std::ops::{Add, Sub};

#[derive(Eq, Hash, PartialEq, Ord, PartialOrd, Debug, Clone, Copy)]
pub struct Coordinate {
    row: i32,
    col: i32,
}

impl Coordinate {
    pub fn from(coordinate: &str) -> Coordinate {
        let split = coordinate.split_once(',').unwrap();
        let x = split.0.parse::<i32>().unwrap();
        let y = split.1.parse::<i32>().unwrap();
        Self { col: x, row: y }
    }

    pub fn rotate(self) -> Coordinate {
        Coordinate {
            row: -self.col,
            col: self.row,
        }
    }

    pub fn flip(self) -> Coordinate {
        Coordinate {
            row: self.col,
            col: self.row,
        }
    }
}

impl Add for Coordinate {
    type Output = Coordinate;

    fn add(self, other: Self) -> Self {
        Self {
            row: self.row + other.row,
            col: self.col + other.col,
        }
    }
}

impl Sub for Coordinate {
    type Output = Coordinate;

    fn sub(self, other: Self) -> Self {
        Coordinate {
            row: self.row - other.row,
            col: self.col - other.col,
        }
    }
}

#[derive(Debug)]
pub struct Grid<E> {
    coordinate_to_element: HashMap<Coordinate, E>,
    element_to_coordinate: HashMap<E, Coordinate>,
}

impl<E> Grid<E>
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
}

impl<E> Default for Grid<E>
where
    E: Eq + Hash + Display + Copy,
{
    fn default() -> Self {
        Self::new()
    }
}

pub fn part_01(manual: &[String]) -> String {
    let connections = parse(manual);

    let (grid, size) = build_grid(&connections);

    String::from(
        grid.coordinate_to_element[&Coordinate {
            row: size / 2,
            col: size / 2,
        }],
    )
}

fn build_grid<'a>(connections: &HashMap<&'a str, HashSet<&'a str>>) -> (Grid<&'a str>, i32) {
    let mut grid: Grid<&str> = Grid::new();

    let mut col = 0;

    let (mut light, mut light_neighbors) = connections.iter().find(|e| e.1.len() == 2).unwrap();
    let mut placed: HashSet<&str> = HashSet::new();

    let coordinate = Coordinate { row: 0, col };
    grid.store(light, coordinate);
    placed.insert(light);

    let mut corner_neighbors = light_neighbors.clone();

    loop {
        // find adjacent light
        for adjacent in light_neighbors.iter() {
            if placed.contains(adjacent) {
                continue;
            }
            let neighbors_of_adjacent = connections.get(adjacent).unwrap();
            if neighbors_of_adjacent.len() > 3 {
                continue;
            }

            light = adjacent;
            light_neighbors = neighbors_of_adjacent;
        }

        // place it
        col += 1;
        let coordinate = Coordinate { row: 0, col };
        grid.store(light, coordinate);
        placed.insert(light);
        corner_neighbors.remove(light);

        if light_neighbors.len() == 2 {
            if corner_neighbors.len() != 1 {
                panic!(
                    "Corner neighbors length mismatch: {:?}",
                    corner_neighbors.len()
                );
            }

            break;
        }
    }

    let size = col;

    for row in 0..size {
        for col in 0..=size {
            let e = grid.element_at(Coordinate { row, col });
            let e = e.unwrap();
            let mut light_connections = connections.get(e).unwrap().clone();
            light_connections.retain(|c| !placed.contains(c));

            let next = light_connections.into_iter().next().unwrap();
            grid.store(next, Coordinate { row: row + 1, col });
            placed.insert(next);
        }
    }
    (grid, size)
}

fn parse(manual: &[String]) -> HashMap<&str, HashSet<&str>> {
    let mut result = HashMap::new();
    for line in manual {
        let (from, targets) = line.split_once('-').unwrap();
        for to in targets.split(',') {
            result.entry(to).or_insert(HashSet::new()).insert(from);
            result.entry(from).or_insert(HashSet::new()).insert(to);
        }
    }
    result
}

pub fn part_02(manual: &[String], c1: &str, c2: &str, c3: &str, target: &str) -> String {
    let connections = parse(manual);
    let (grid, _) = build_grid(&connections);

    let c1 = Coordinate::from(c1);
    let c2 = Coordinate::from(c2);
    let c3 = Coordinate::from(c3);

    let offset_c2_c1 = c2 - c1;
    let offset_c3_c1 = c3 - c1;

    let p1 = *grid.element_to_coordinate.get("1").unwrap();
    let p2 = *grid.element_to_coordinate.get("2").unwrap();
    let p3 = *grid.element_to_coordinate.get("3").unwrap();
    let p_target = *grid.element_to_coordinate.get(target).unwrap();

    let offset_p2_p1 = p2 - p1;
    let offset_p3_p1 = p3 - p1;

    fn orient(c: Coordinate, flip: bool, times_rotate: i32) -> Coordinate {
        let mut result = c;
        if flip {
            result = c.flip()
        }
        for _ in 0..times_rotate {
            result = result.rotate()
        }
        result
    }

    for flip in [true, false] {
        for turns in 0..4 {
            let orient_p2_p1 = orient(offset_p2_p1, flip, turns);
            let orient_p3_p1 = orient(offset_p3_p1, flip, turns);
            if orient_p2_p1 == offset_c2_c1 && orient_p3_p1 == offset_c3_c1 {
                let result = orient(p_target.sub(p1), flip, turns) + c1;
                return format!("{},{}", result.col, result.row);
            }
        }
    }

    panic!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    fn sample() -> Vec<String> {
        #[rustfmt::skip]
        let manual = [
            "7-8",
            "6-9,8",
            "1-4,6",
            "5-7,6,2",
            "9-2,4",
            "3-1",
            "8-3",
        ]
        .iter()
        .map(|&s| s.to_string())
        .collect::<Vec<_>>();
        manual
    }

    #[test]
    fn solve_example_part1() {
        let manual = sample();

        assert_eq!(part_01(&manual), "6")
    }

    #[test]
    fn solve_part_1() {
        let file = "resources/day06.txt";
        let manual = files::parse_lines_from(file);

        assert_eq!(part_01(&manual), "1142")
    }

    #[test]
    fn coordinate_rotate() {
        let c1 = Coordinate { row: 15, col: 15 };
        assert_eq!(c1.rotate(), Coordinate { row: -15, col: 15 });
        assert_eq!(c1.rotate().rotate(), Coordinate { row: -15, col: -15 });
        assert_eq!(
            c1.rotate().rotate().rotate(),
            Coordinate { row: 15, col: -15 }
        );
        assert_eq!(
            c1.rotate().rotate().rotate().rotate(),
            Coordinate { row: 15, col: 15 }
        );
        assert_eq!(
            c1.rotate().rotate().rotate().rotate().rotate(),
            Coordinate { row: -15, col: 15 }
        );
    }

    #[test]
    fn coordinate_flip() {
        let c1 = Coordinate { row: 10, col: 20 };
        assert_eq!(c1.flip(), Coordinate { row: 20, col: 10 });
        assert_eq!(c1.flip().flip(), Coordinate { row: 10, col: 20 });
    }

    #[test]
    fn solve_part_2_example() {
        let manual = sample();

        assert_eq!(part_02(&manual, "11,20", "10,22", "12,20", "7"), "12,22")
    }
    #[test]
    fn solve_part_2() {
        let file = "resources/day06.txt";
        let manual = files::parse_lines_from(file);

        assert_eq!(part_02(&manual, "47,30", "29,59", "56,35", "2026"), "35,57")
    }
}
