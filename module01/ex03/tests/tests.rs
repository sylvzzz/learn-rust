use m01_ex03::{extract_quoted, longest, Tokenizer};

#[test]
fn longest_str() {
    assert_eq!(longest("north", "up"), "north");
    assert_eq!(longest("up", "north"), "north");
    assert_eq!(longest("abc", "xyz"), "abc");
}

#[test]
fn longest_with_different_scopes() {
    let outer = String::from("a long name");
    let result;
    {
        let inner = String::from("short");
        result = longest(&outer, &inner).len();
    }
    assert_eq!(result, 11);
}

#[test]
fn quoted() {
    assert_eq!(
        extract_quoted(r#"say "hello there" now"#),
        Some("hello there")
    );
    assert_eq!(extract_quoted(r#""""#), Some(""));
    assert_eq!(extract_quoted(r#"a "b" "c""#), Some("b"));
    assert_eq!(extract_quoted(r#"no "end"#), None);
    assert_eq!(extract_quoted("nothing"), None);
}

#[test]
fn tokenizes() {
    let mut t = Tokenizer::new("  MOVE   north\n");
    assert_eq!(t.next_token(), Some("MOVE"));
    assert_eq!(t.rest(), "north\n");
    assert_eq!(t.next_token(), Some("north"));
    assert_eq!(t.next_token(), None);
    assert_eq!(t.rest(), "");
    assert_eq!(t.next_token(), None);
}

#[test]
fn verb_then_rest() {
    let mut t = Tokenizer::new("TAKE rusty sword");
    assert_eq!(t.next_token(), Some("TAKE"));
    assert_eq!(t.rest(), "rusty sword");
}

#[test]
fn tokens_outlive_the_tokenizer() {
    let line = String::from("TAKE rusty sword");
    let first;
    let second;
    {
        let mut t = Tokenizer::new(&line);
        first = t.next_token();
        second = t.next_token();
    }
    assert_eq!(first, Some("TAKE"));
    assert_eq!(second, Some("rusty"));
}

#[test]
fn empty_input() {
    let mut t = Tokenizer::new("");
    assert_eq!(t.next_token(), None);
    assert_eq!(t.rest(), "");
}
