use m03_ex03::{group_by_len, reachable, top_players, word_freq};
use std::collections::{BTreeMap, BTreeSet, HashMap};

fn owned(v: &[(&str, usize)]) -> Vec<(String, usize)> {
    v.iter().map(|(w, c)| (w.to_string(), *c)).collect()
}

#[test]
fn frequencies() {
    assert_eq!(
        word_freq("Hello, hello world! The world... says HELLO"),
        owned(&[("hello", 3), ("world", 2), ("says", 1), ("the", 1)])
    );
    assert_eq!(word_freq("  -- ... !! "), owned(&[]));
    assert_eq!(word_freq(""), owned(&[]));
}

#[test]
fn top() {
    let scores = [("bob", 10), ("alice", 30), ("carol", 10), ("dan", 5)];
    assert_eq!(top_players(&scores, 3), vec!["alice", "bob", "carol"]);
    assert_eq!(top_players(&scores, 10).len(), 4);
    assert!(top_players(&scores, 0).is_empty());
    assert!(top_players(&[], 2).is_empty());
}

#[test]
fn groups() {
    let mut expected = BTreeMap::new();
    expected.insert(3, vec!["sun".to_string(), "pão".to_string()]);
    expected.insert(5, vec!["north".to_string(), "bread".to_string()]);
    expected.insert(1, vec!["a".to_string()]);
    assert_eq!(
        group_by_len(&["sun", "north", "a", "pão", "bread"]),
        expected
    );
    assert!(group_by_len(&[]).is_empty());
}

fn world() -> HashMap<&'static str, Vec<&'static str>> {
    HashMap::from([
        ("square", vec!["bakery", "gate"]),
        ("bakery", vec!["square"]),
        ("gate", vec!["square", "ruins", "void"]),
        ("ruins", vec!["ruins", "gate"]),
        ("cave", vec!["square"]),
    ])
}

fn set(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn walks_the_world() {
    let w = world();
    assert_eq!(
        reachable(&w, "square"),
        set(&["bakery", "gate", "ruins", "square"])
    );
    assert_eq!(
        reachable(&w, "ruins"),
        set(&["bakery", "gate", "ruins", "square"])
    );
    assert_eq!(
        reachable(&w, "cave"),
        set(&["bakery", "cave", "gate", "ruins", "square"])
    );
}

#[test]
fn unknown_start() {
    assert_eq!(reachable(&world(), "void"), set(&[]));
    assert_eq!(reachable(&HashMap::new(), "square"), set(&[]));
}
