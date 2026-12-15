use m01_ex00::{join_owned, keep_longer, push_owned, split_parity};

#[test]
fn push() {
    let v = vec![1, 2];
    let v = push_owned(v, 3);
    assert_eq!(v, vec![1, 2, 3]);
    assert_eq!(push_owned(Vec::new(), 7), vec![7]);
}

#[test]
fn longer() {
    assert_eq!(keep_longer("alice".into(), "bob".into()), "alice");
    assert_eq!(keep_longer("bob".into(), "alice".into()), "alice");
    assert_eq!(keep_longer("abc".into(), "xyz".into()), "abc");
}

#[test]
fn join_reuses_buffer() {
    let mut a = String::with_capacity(64);
    a.push_str("item");
    let ptr = a.as_ptr();
    let joined = join_owned(a, '.', "herbs");
    assert_eq!(joined, "item.herbs");
    assert_eq!(
        joined.as_ptr(),
        ptr,
        "join_owned must reuse the buffer of `a`"
    );
}

#[test]
fn parity() {
    assert_eq!(
        split_parity(vec![1, 2, 3, 4, -6, 7, 0]),
        (vec![2, 4, -6, 0], vec![1, 3, 7])
    );
    assert_eq!(split_parity(vec![]), (vec![], vec![]));
    assert_eq!(split_parity(vec![-3]), (vec![], vec![-3]));
}
