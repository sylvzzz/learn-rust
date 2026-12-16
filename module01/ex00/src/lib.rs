//! module01/ex00 — moves

/// Takes ownership of `v`, pushes `x`, gives it back.
pub fn push_owned(mut v: Vec<i32>, x: i32) -> Vec<i32> {
    v.push(x);
    return v;
}

/// Returns the longer string (first on tie).
pub fn keep_longer(a: String, b: String) -> String {
    if b.len() > a.len() {
        return b.to_string();
    }
    return a.to_string()
}

/// Returns a + sep + b, reusing a's buffer.
pub fn join_owned(mut a: String, sep: char, b: &str) -> String {
    // isto nao da e porque?
    // o exercicio espera que o adress de a
    // se mantenha, e format! irá criar um
    // novo adress para o buffer
    // return format!("{}{}{}", a, sep, b)

    a.push(sep);
    a.push_str(b);
    return a
}

/// Consumes `v` and returns (evens, odds), order kept.
pub fn split_parity(v: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
    let mut evens: Vec<i32> = vec![];
    let mut odds: Vec<i32> = vec![];

    for i in v {
        if i % 2 == 0 {
            evens.push(i);
        }
        else {
            odds.push(i);
        }
    }
    return (evens, odds);
}
