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
        Self {
            name: name.to_string(),
            hp: Self::START_HP,
            max_hp: Self::START_HP,
        }
    }

    pub fn name(&self) -> &str {
        return &self.name;
    }

    pub fn hp(&self) -> u32 {
        return self.hp;
    }

    pub fn max_hp(&self) -> u32 {
        return self.max_hp;
    }

    pub fn take_damage(&mut self, dmg: u32) {
        if dmg >= self.hp {
            self.hp = 0;
        }
        else {
            self.hp = self.hp - dmg;
        }
    }

    pub fn heal(&mut self, amount: u32) {
        if amount >= self.max_hp {
            self.hp = self.max_hp;
        } else {
            self.hp = self.hp + amount;
        }
    }

    pub fn is_alive(&self) -> bool {
        if self.hp > 0 {
            return true;
        }
        return false;
    }

    pub fn respawn(&mut self) {
        self.hp = self.max_hp / 2;
    }
}

impl fmt::Display for Player {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_alive() {
            // writes into f buffer
            write!(f, "{} [{}/{} HP]", self.name, self.hp, self.max_hp)
        } else {
            write!(f, "{} [{}/{} HP] (dead)", self.name, self.hp, self.max_hp)
        }
    }
}
