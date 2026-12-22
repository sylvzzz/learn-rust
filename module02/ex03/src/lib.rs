//! module02/ex03 — traits

pub trait Describe {
    /// Display name.
    fn name(&self) -> String;

    /// One-line description.
    fn describe(&self) -> String;

    /// "== NAME IN UPPERCASE ==". Default method: write it here, once.
    fn headline(&self) -> String {
        format!("== {} ==", self.name().to_uppercase())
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
        // return a copy of String, not &str
        return self.name.clone();
    }

    fn describe(&self) -> String {
        format!("{} ({}, {}kg)", self.name, self.id, self.weight)
    }
}

impl Describe for Npc {
    fn name(&self) -> String {
        // return a copy of String, not &str
        return self.name.clone();
    }

    fn describe(&self) -> String {
        match self.role {
            Role::Enemy => format!("{}, an enemy with {} HP", self.name, self.hp),
            Role::Dialogue => format!("{}, who likes to talk", self.name),
            Role::QuestGiver => format!("{}, who has a quest for you", self.name),
        }
    }
}

impl Describe for Room {
    fn name(&self) -> String {
        // return a copy of String, not &str
        return self.name.clone();
    }

    fn describe(&self) -> String {
        if self.exits.is_empty() {
            format!("{}. Exits: none", self.name)
        } else {
            format!("{}. Exits: {}", self.name, self.exits.join(", "))
        }
    }
}

/*
A diferença é o tipo dos elementos da slice:

- &[T], com T: Describe, contém elementos todos do mesmo tipo. Pode ser uma slice de Item ou uma slice de Npc, mas não uma mistura dos dois.
- &[&dyn Describe] contém referências a valores que implementam Describe, por isso pode misturar Item, Npc e Room.

Podes pôr essa explicação no comentário e implementar as funções assim:

// &[T] tem elementos todos do mesmo tipo T.
// &[&dyn Describe] pode misturar tipos que implementam Describe,
// como Item, Npc e Room.
*/

/// Static dispatch.
pub fn describe_all<T: Describe>(things: &[T]) -> Vec<String> {
    return things.iter().map(|thing| thing.describe()).collect()
}

/// Dynamic dispatch. First on tie, None if empty.
pub fn longest_description(things: &[&dyn Describe]) -> Option<String> {
    let mut longest: Option<String> = None;

    for thing in things {
        let description = thing.describe();

        if longest
            .as_ref()
            .is_none_or(|current| description.len() > current.len())
        {
            longest = Some(description);
        }
    }

    return longest;
}
