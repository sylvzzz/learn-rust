//! module02/ex01 — direction

use std::fmt;

use crate::Direction::{Down, East, North, South, West};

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
        let chosen = s.trim().to_lowercase();

        if chosen == "north" || chosen == "n" {
            return Some(Self::North);
        } else if chosen == "south" || chosen == "s" {
            return Some(Self::South);
        } else if chosen == "east" || chosen == "e" {
            return Some(Self::East);
        } else if chosen == "west" || chosen == "w" {
            return Some(Self::West);
        } else if chosen == "up" || chosen == "u" {
            return Some(Self::Up);
        } else if chosen == "down" || chosen == "d" {
            return Some(Self::Down);
        }
        return None;
    }

    pub fn opposite(self) -> Direction {
        if self == Self::North {
            return Self::South;
        } 
        
        if self == Self::South {
            return Self::North;
        } 
        
        if self == Self::East {
            return Self::West;
        }
        
        if self == Self::West {
            return Self::East;
        } 
        
        if self == Self::Up {
            return Self::Down;
        }

        return Self::Up;
    }

    /// Every direction, in declaration order.
    pub fn all() -> [Direction; 6] {
        [
            Direction::North,
            Direction::South,
            Direction::East,
            Direction::West,
            Direction::Up,
            Direction::Down,
        ]
    }
}




impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        // this previous solution of mine
        // causes stack overflow because write already does .to_string()
        // habits of coming from python thinking everything is ez
        // write!(f, "{}", self.to_string().to_lowercase())
        
        match self {
            Direction::North => write!(f, "north"),
            Direction::South => write!(f, "south"),
            Direction::East => write!(f, "east"),
            Direction::West => write!(f, "west"),
            Direction::Up => write!(f, "up"),
            Direction::Down => write!(f, "down"),
        }
    }
}