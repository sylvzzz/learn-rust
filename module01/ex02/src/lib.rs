//! module01/ex02 — slices

/// First whitespace-separated word, or "".
pub fn first_word(s: &str) -> &str {
    // split_whitespace skips lrepeated spaces and yields &str views into s (no copy)
    // next() returns an Option: Some(word), or None if s is empty/only spaces ""
    s.split_whitespace().next().unwrap_or("")
}

/// Splits a command line into (verb, rest).
pub fn split_command(line: &str) -> (&str, &str) {
    todo!()
}

/// The slice without its first and last element.
pub fn middle<T>(v: &[T]) -> &[T] {
    todo!()
}

/// Longest run of equal consecutive values (first on tie).
pub fn longest_run(v: &[i32]) -> &[i32] {
    todo!()
}
