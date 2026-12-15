use m01_ex02::{first_word, longest_run, middle, split_command};

#[test]
fn first_words() {
    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(first_word("   MOVE north"), "MOVE");
    assert_eq!(first_word("single"), "single");
    assert_eq!(first_word(""), "");
    assert_eq!(first_word(" \t\n"), "");
}

#[test]
fn first_word_is_a_view() {
    let s = String::from("  TAKE herbs");
    let w = first_word(&s);
    let start = s.as_ptr() as usize;
    assert_eq!(w.as_ptr() as usize, start + 2);
}

#[test]
fn commands() {
    assert_eq!(
        split_command("  CHAT GLOBAL  hello there \n"),
        ("CHAT", "GLOBAL  hello there")
    );
    assert_eq!(split_command("LOOK"), ("LOOK", ""));
    assert_eq!(split_command("MOVE\tnorth"), ("MOVE", "north"));
    assert_eq!(split_command("TAKE rusty sword"), ("TAKE", "rusty sword"));
    assert_eq!(split_command(""), ("", ""));
}

#[test]
fn middles() {
    assert_eq!(middle(&[1, 2, 3, 4]), &[2, 3]);
    assert_eq!(middle(&["a", "b", "c"]), &["b"]);
    assert!(middle(&[1, 2]).is_empty());
    assert!(middle::<u8>(&[]).is_empty());
}

#[test]
fn runs() {
    assert_eq!(longest_run(&[1, 2, 2, 3, 3, 3, 2]), &[3, 3, 3]);
    assert_eq!(longest_run(&[5, 5, 1, 1]), &[5, 5]);
    assert_eq!(longest_run(&[7]), &[7]);
    assert_eq!(longest_run(&[1, 2, 3]), &[1]);
    assert!(longest_run(&[]).is_empty());
    assert_eq!(longest_run(&[0, 4, 4, 4, 4]), &[4, 4, 4, 4]);
}
