//! module01/ex01 — borrow

/// Sum without overflow.
pub fn sum(values: &[i32]) -> i64 {
    let mut total: i64 = 0;

    for &i in values {
        total = total
            .checked_add(i64::from(i))
            .expect("overflowed");
        // checked add devolve none 
    }
    return total;
}

/// Pushes `x` two times.
pub fn push_twice(v: &mut Vec<i32>, x: i32) {
    todo!()
}

/// Swaps the first and last element (no-op if len < 2).
pub fn swap_ends(v: &mut [i32]) {
    todo!()
}

/// Trims and lowercases `name` in place.
pub fn normalize_name(name: &mut String) {
    todo!()
}
