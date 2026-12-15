//! module01/ex03 — lifetimes

/// The longer of the two (first on tie).
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

/// Text between the first pair of double quotes.
pub fn extract_quoted(s: &str) -> Option<&str> {
    todo!()
}

/// Walks a line token by token, without allocating.
pub struct Tokenizer<'a> {
    rest: &'a str,
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        todo!()
    }

    /// Next whitespace-separated token.
    pub fn next_token(&mut self) -> Option<&'a str> {
        todo!()
    }

    /// What is left, without leading whitespace.
    pub fn rest(&self) -> &'a str {
        todo!()
    }
}
