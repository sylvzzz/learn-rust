//! module04/ex01 — channels

use std::sync::mpsc::{Receiver, Sender};

/// One worker thread uppercases the lines; order kept.
pub fn uppercase_worker(lines: Vec<String>) -> Vec<String> {
    todo!()
}

/// `producers` threads send (id, k) through clones of one Sender. Sorted result.
pub fn fan_in(producers: usize, per_producer: usize) -> Vec<(usize, usize)> {
    todo!()
}

#[derive(Debug, Default)]
pub struct Broadcaster {
    subscribers: Vec<Sender<String>>,
}

impl Broadcaster {
    pub fn new() -> Self {
        todo!()
    }

    pub fn subscribe(&mut self) -> Receiver<String> {
        todo!()
    }

    /// Sends to every live subscriber, drops the dead ones. Returns how many got it.
    pub fn broadcast(&mut self, msg: &str) -> usize {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
