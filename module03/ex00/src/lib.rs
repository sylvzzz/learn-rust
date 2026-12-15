//! module03/ex00 — errors

use std::fmt;

pub const MAX_HP: u32 = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingSeparator,
    NotANumber(String),
    OutOfRange(u32),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for ParseError {}

pub fn parse_hp(s: &str) -> Result<u32, ParseError> {
    todo!()
}

pub fn parse_pair(s: &str) -> Result<(String, u32), ParseError> {
    todo!()
}

/// No loop allowed.
pub fn sum_hp(list: &str) -> Result<u32, ParseError> {
    todo!()
}
