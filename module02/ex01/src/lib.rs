//! module02/ex01 — direction

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    North,
    South,
    East,
    West,
    Up,
    Down,
}

impl Direction {
    /// Case-insensitive, trims, accepts "north" and "n".
    pub fn parse(s: &str) -> Option<Direction> {
        todo!()
    }

    pub fn opposite(self) -> Direction {
        todo!()
    }

    /// Every direction, in declaration order.
    pub fn all() -> [Direction; 6] {
        todo!()
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}
