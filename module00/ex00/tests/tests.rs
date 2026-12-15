use m00_ex00::{greet, handshake};

#[test]
fn greets_a_name() {
    assert_eq!(greet("alice"), "Hello, alice!");
}

#[test]
fn trims_the_name() {
    assert_eq!(greet("  bob \n"), "Hello, bob!");
}

#[test]
fn empty_name_is_a_stranger() {
    assert_eq!(greet(""), "Hello, stranger!");
    assert_eq!(greet("   \t"), "Hello, stranger!");
}

#[test]
fn handshake_matches_tap() {
    assert_eq!(handshake(1), "OK hello proto=1");
    assert_eq!(handshake(42), "OK hello proto=42");
}
