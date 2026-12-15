use m04_ex02::{count_concurrently, Registry};
use std::thread;

#[test]
fn counts() {
    assert_eq!(count_concurrently(8, 10_000), 80_000);
    assert_eq!(count_concurrently(1, 5), 5);
    assert_eq!(count_concurrently(0, 5), 0);
}

#[test]
fn join_leave_move() {
    let r = Registry::new();
    assert!(r.join("alice", "loc.square"));
    assert!(r.join("bob", "loc.square"));
    assert!(!r.join("alice", "loc.bakery"), "name already taken");
    assert_eq!(r.players_in("loc.square"), vec!["alice", "bob"]);
    assert!(r.players_in("loc.bakery").is_empty());
    assert_eq!(
        r.move_to("bob", "loc.bakery"),
        Some("loc.square".to_string())
    );
    assert_eq!(r.players_in("loc.bakery"), vec!["bob"]);
    assert_eq!(r.move_to("ghost", "loc.bakery"), None);
    assert_eq!(r.online(), 2);
    assert_eq!(r.leave("alice"), Some("loc.square".to_string()));
    assert_eq!(r.leave("alice"), None);
    assert_eq!(r.online(), 1);
}

#[test]
fn clones_share_state() {
    let a = Registry::new();
    let b = a.clone();
    assert!(a.join("alice", "loc.square"));
    assert_eq!(b.online(), 1);
    assert_eq!(b.leave("alice"), Some("loc.square".to_string()));
    assert_eq!(a.online(), 0);
}

#[test]
fn concurrent_joins() {
    let r = Registry::new();
    let handles: Vec<_> = (0..16)
        .map(|i| {
            let r = r.clone();
            thread::spawn(move || r.join(&format!("p{i:02}"), "loc.square"))
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().ok(), Some(true));
    }
    assert_eq!(r.online(), 16);
    assert_eq!(
        r.players_in("loc.square").first().map(String::as_str),
        Some("p00")
    );
}

#[test]
fn same_name_race_has_one_winner() {
    let r = Registry::new();
    let handles: Vec<_> = (0..16)
        .map(|_| {
            let r = r.clone();
            thread::spawn(move || r.join("alice", "loc.square"))
        })
        .collect();
    let winners = handles
        .into_iter()
        .map(|h| h.join().unwrap_or(false))
        .filter(|&won| won)
        .count();
    assert_eq!(winners, 1);
    assert_eq!(r.online(), 1);
}
