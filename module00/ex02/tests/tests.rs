use m00_ex02::{caesar, count_words, is_palindrome};

#[test]
fn palindromes() {
    assert!(is_palindrome("A man, a plan, a canal: Panama"));
    assert!(is_palindrome("racecar"));
    assert!(is_palindrome(""));
    assert!(is_palindrome("!!"));
    assert!(!is_palindrome("hello"));
    assert!(!is_palindrome("ab"));
}

#[test]
fn caesar_shifts() {
    assert_eq!(caesar("Hello, World!", 3), "Khoor, Zruog!");
    assert_eq!(caesar("abc", -1), "zab");
    assert_eq!(caesar("xyz", 29), "abc");
    assert_eq!(caesar("ABC", -27), "ZAB");
    assert_eq!(caesar("Same", 26), "Same");
}

#[test]
fn caesar_leaves_non_ascii_alone() {
    assert_eq!(caesar("ação", 1), "bçãp");
}

#[test]
fn words() {
    assert_eq!(count_words(""), 0);
    assert_eq!(count_words("   "), 0);
    assert_eq!(count_words("LOOK"), 1);
    assert_eq!(count_words("  CHAT  GLOBAL hi \n"), 3);
}
