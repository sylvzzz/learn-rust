//! module00/ex02 — strings

/// Palindrome check ignoring case and non-alphanumeric characters.
pub fn is_palindrome(s: &str) -> bool {
    let rev: String = s.to_lowercase().chars().rev().collect();
    s == rev
}

/// Caesar cipher on ASCII letters only. `shift` may be negative or > 26.
pub fn caesar(s: &str, shift: i32) -> String {
    let shift = shift.rem_euclid(26) as u8;
    let mut shifted = String::new();

    for c in s.chars() {
        let base = match c {
            'A'..='Z' => b'A',
            'a'..='z' => b'a',
            _ => {
                shifted.push(c);
                continue;
            }
        };

        let posicao = c as u8 - base;
        let nova_posicao = (posicao + shift) % 26;
        shifted.push(char::from(base + nova_posicao));
    }

    return shifted;
}

/// Number of whitespace-separated words.
pub fn count_words(s: &str) -> usize {
    // s.chars().nth(i).
    s.split_whitespace().count()
}
