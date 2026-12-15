use m04_ex00::{parallel_sum, spawn_and_collect};

#[test]
fn sums() {
    let data: Vec<u64> = (1..=1000).collect();
    for workers in [0, 1, 2, 3, 7, 1000, 5000] {
        assert_eq!(parallel_sum(&data, workers), 500_500, "workers = {workers}");
    }
}

#[test]
fn empty_data() {
    assert_eq!(parallel_sum(&[], 4), 0);
    assert_eq!(parallel_sum(&[], 0), 0);
}

#[test]
fn big_numbers() {
    let data = vec![u32::MAX as u64; 10];
    assert_eq!(parallel_sum(&data, 3), u32::MAX as u64 * 10);
}

#[test]
fn collects_in_order() {
    assert_eq!(spawn_and_collect(5), vec![0, 1, 4, 9, 16]);
    assert!(spawn_and_collect(0).is_empty());
    assert_eq!(spawn_and_collect(64).len(), 64);
}
