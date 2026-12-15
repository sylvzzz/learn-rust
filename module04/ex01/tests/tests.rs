use m04_ex01::{fan_in, uppercase_worker, Broadcaster};

#[test]
fn uppercases_in_order() {
    let input: Vec<String> = ["look", "move north", "chat global olá"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(
        uppercase_worker(input),
        vec!["LOOK", "MOVE NORTH", "CHAT GLOBAL OLÁ"]
    );
    assert!(uppercase_worker(Vec::new()).is_empty());
}

#[test]
fn many_lines() {
    let input: Vec<String> = (0..1000).map(|i| format!("line{i}")).collect();
    let out = uppercase_worker(input);
    assert_eq!(out.len(), 1000);
    assert_eq!(out[999], "LINE999");
}

#[test]
fn fans_in() {
    let got = fan_in(4, 3);
    let mut expected = Vec::new();
    for id in 0..4 {
        for k in 0..3 {
            expected.push((id, k));
        }
    }
    assert_eq!(got, expected);
    assert!(fan_in(0, 10).is_empty());
    assert!(fan_in(10, 0).is_empty());
}

#[test]
fn broadcasts_to_everyone() {
    let mut b = Broadcaster::new();
    assert!(b.is_empty());
    let r1 = b.subscribe();
    let r2 = b.subscribe();
    assert_eq!(b.broadcast("EVT GLOBAL CHAT alice hi"), 2);
    assert_eq!(
        r1.try_recv().ok(),
        Some("EVT GLOBAL CHAT alice hi".to_string())
    );
    assert_eq!(
        r2.try_recv().ok(),
        Some("EVT GLOBAL CHAT alice hi".to_string())
    );
}

#[test]
fn dead_subscribers_are_dropped() {
    let mut b = Broadcaster::new();
    let r1 = b.subscribe();
    let r2 = b.subscribe();
    let r3 = b.subscribe();
    drop(r2);
    assert_eq!(b.len(), 3);
    assert_eq!(b.broadcast("one"), 2);
    assert_eq!(b.len(), 2);
    drop(r1);
    assert_eq!(b.broadcast("two"), 1);
    assert_eq!(r3.try_iter().collect::<Vec<_>>(), vec!["one", "two"]);
    drop(r3);
    assert_eq!(b.broadcast("three"), 0);
    assert!(b.is_empty());
}
