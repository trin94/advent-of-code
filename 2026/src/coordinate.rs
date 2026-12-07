use std::ops::{Add, Sub};
use std::str::FromStr;

#[derive(Eq, Hash, PartialEq, Ord, PartialOrd, Debug, Clone, Copy)]
pub struct Coordinate {
    pub(crate) row: i32,
    pub(crate) col: i32,
}

impl Coordinate {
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

impl FromStr for Coordinate {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let split = s.split_once(',').unwrap();
        let x = split.0.parse::<i32>().unwrap();
        let y = split.1.parse::<i32>().unwrap();
        Ok(Self { row: y, col: x })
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
        Self {
            row: self.row - other.row,
            col: self.col - other.col,
        }
    }
}
