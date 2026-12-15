//! module04/ex02 — shared_state

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// `threads` threads increment one shared counter `per_thread` times each.
pub fn count_concurrently(threads: usize, per_thread: usize) -> usize {
    todo!()
}

/// player name -> room id. Clones share the same data.
#[derive(Debug, Clone, Default)]
pub struct Registry {
    inner: Arc<Mutex<HashMap<String, String>>>,
}

impl Registry {
    pub fn new() -> Self {
        todo!()
    }

    /// False if the name is taken.
    pub fn join(&self, name: &str, room: &str) -> bool {
        todo!()
    }

    /// The room the player was in.
    pub fn leave(&self, name: &str) -> Option<String> {
        todo!()
    }

    /// The previous room, None if the player is not online.
    pub fn move_to(&self, name: &str, room: &str) -> Option<String> {
        todo!()
    }

    /// Sorted names.
    pub fn players_in(&self, room: &str) -> Vec<String> {
        todo!()
    }

    pub fn online(&self) -> usize {
        todo!()
    }
}
