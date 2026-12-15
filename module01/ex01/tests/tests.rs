use m01_ex01::{normalize_name, push_twice, sum, swap_ends};

#[test]
fn sums() {
    assert_eq!(sum(&[]), 0);
    assert_eq!(sum(&[1, 2, 3, -10]), -4);
    assert_eq!(sum(&[i32::MAX, i32::MAX]), 4_294_967_294);
    assert_eq!(sum(&[i32::MIN, i32::MIN]), -4_294_967_296);
}

#[test]
fn sum_borrows_only() {
    let v = vec![5, 5];
    let _ = sum(&v);
    assert_eq!(v.len(), 2); // still ours
}

#[test]
fn pushes() {
    let mut v = vec![1];
    push_twice(&mut v, 9);
    assert_eq!(v, vec![1, 9, 9]);
}

#[test]
fn swaps() {
    let mut v = [1, 2, 3, 4];
    swap_ends(&mut v);
    assert_eq!(v, [4, 2, 3, 1]);
    let mut one = [1];
    swap_ends(&mut one);
    assert_eq!(one, [1]);
    let mut none: [i32; 0] = [];
    swap_ends(&mut none);
    let mut v = vec![1, 2, 3];
    swap_ends(&mut v[1..]);
    assert_eq!(v, vec![1, 3, 2]);
}

#[test]
fn normalizes() {
    let mut name = String::from("  Alice \n");
    normalize_name(&mut name);
    assert_eq!(name, "alice");
    let mut name = String::from("BOB");
    normalize_name(&mut name);
    assert_eq!(name, "bob");
    let mut name = String::from("   ");
    normalize_name(&mut name);
    assert_eq!(name, "");
}
