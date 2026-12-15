//! module02/ex00 — player

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    name: String,
    hp: u32,
    max_hp: u32,
}

impl Player {
    pub const START_HP: u32 = 100;

    pub fn new(name: &str) -> Self {
        todo!()
    }

    pub fn name(&self) -> &str {
        todo!()
    }

    pub fn hp(&self) -> u32 {
        todo!()
    }

    pub fn max_hp(&self) -> u32 {
        todo!()
    }

    pub fn take_damage(&mut self, dmg: u32) {
        todo!()
    }

    pub fn heal(&mut self, amount: u32) {
        todo!()
    }

    pub fn is_alive(&self) -> bool {
        todo!()
    }

    pub fn respawn(&mut self) {
        todo!()
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}
