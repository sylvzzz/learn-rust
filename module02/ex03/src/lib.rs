//! module02/ex03 — traits

pub trait Describe {
    /// Display name.
    fn name(&self) -> String;

    /// One-line description.
    fn describe(&self) -> String;

    /// "== NAME IN UPPERCASE ==". Default method: write it here, once.
    fn headline(&self) -> String {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub weight: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Dialogue,
    QuestGiver,
    Enemy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Npc {
    pub name: String,
    pub role: Role,
    pub hp: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub exits: Vec<String>,
}

impl Describe for Item {
    fn name(&self) -> String {
        todo!()
    }

    fn describe(&self) -> String {
        todo!()
    }
}

impl Describe for Npc {
    fn name(&self) -> String {
        todo!()
    }

    fn describe(&self) -> String {
        todo!()
    }
}

impl Describe for Room {
    fn name(&self) -> String {
        todo!()
    }

    fn describe(&self) -> String {
        todo!()
    }
}

/// Static dispatch.
pub fn describe_all<T: Describe>(things: &[T]) -> Vec<String> {
    todo!()
}

/// Dynamic dispatch. First on tie, None if empty.
pub fn longest_description(things: &[&dyn Describe]) -> Option<String> {
    todo!()
}
