//! module01/ex02 — slices

/// First whitespace-separated word, or "".
pub fn first_word(s: &str) -> &str {
    // split_whitespace skips lrepeated spaces and yields &str views into s (no copy)
    // next() returns an Option: Some(word), or None if s is empty/only spaces ""
    return s.split_whitespace().next().unwrap_or("")
}

/// Splits a command line into (verb, rest).
pub fn split_command(line: &str) -> (&str, &str) {
    let line = line.trim_start();

    // kinda a try catch of rust
    // enum Option<T> {
    //    Some(T),  this on success
    //    None,     if none, errror, handle it
    //}
    match line.split_once(char::is_whitespace) {
        Some((command, args)) => (command, args.trim()),
        None => (line, ""),
    }
}

/// The slice without its first and last element.
pub fn middle<T>(v: &[T]) -> &[T] {
    if v.len() < 2 {
        return &[];
    }

    // a rust slice,
    // everything excluding the first and last
    &v[1..v.len() - 1]
}

/// Longest run of equal consecutive values (first on tie).
pub fn longest_run(v: &[i32]) -> &[i32] {
    if v.is_empty() {
        return v;
    }

    let mut run_start = 0;
    let mut best_start = 0;
    let mut best_len = 1;

    for i in 1..v.len() {
        if v[i] != v[i - 1] {
            run_start = i;
        }

        let run_len = i - run_start + 1;
        if run_len > best_len {
            best_start = run_start;
            best_len = run_len;
        }
    }

    &v[best_start..best_start + best_len]
}
