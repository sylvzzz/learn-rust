//! module00/ex00 — hello

/// Returns "Hello, <name>!" (name trimmed) or "Hello, stranger!" when empty.
pub fn greet(name: &str) -> String {
    if name.trim().is_empty()
    {
        return "Hello, stranger!".to_string();
    }
    return format!("Hello, {}!", name.trim());
}

/// Returns the TAP greeting: "OK hello proto=<proto>".
pub fn handshake(proto: u32) -> String {
    return format!("OK hello proto={}", proto);
}
