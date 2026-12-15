//! module03/ex03 — iterators

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Sorted by count (desc), then word (asc). No for/while.
pub fn word_freq(text: &str) -> Vec<(String, usize)> {
    todo!()
}

/// The n best names by score (desc), then name (asc). No for/while.
pub fn top_players(scores: &[(&str, u32)], n: usize) -> Vec<String> {
    todo!()
}

/// Words grouped by length in chars, order kept. No for/while.
pub fn group_by_len(words: &[&str]) -> BTreeMap<usize, Vec<String>> {
    todo!()
}

/// Every room reachable from `start`, `start` included.
pub fn reachable(exits: &HashMap<&str, Vec<&str>>, start: &str) -> BTreeSet<String> {
    todo!()
}
