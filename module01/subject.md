# Module 01 — Ownership & Borrowing

> Moves, clones, `&` and `&mut`, slices, lifetimes. The part of Rust that has no equivalent in C — and the reason TAP can be memory safe without a garbage collector.

The general rules from module 00 apply. Read The Rust Book chapter 4 and 10.3 first.

Before each exercise, ask yourself for every parameter: *does this function need to **own** it, **read** it, or **change** it?* The signature is the answer.

---

## ex00 — moves

| | |
|---|---|
| Turn-in | `ex00/src/lib.rs` |
| Functions | `push_owned`, `keep_longer`, `join_owned`, `split_parity` |

```rust
pub fn push_owned(v: Vec<i32>, x: i32) -> Vec<i32>;
pub fn keep_longer(a: String, b: String) -> String;
pub fn join_owned(a: String, sep: char, b: &str) -> String;
pub fn split_parity(v: Vec<i32>) -> (Vec<i32>, Vec<i32>);
```

- `push_owned` takes the vector, pushes `x`, gives it back. No clone allowed.
- `keep_longer` returns the longer string (by `len()`), the first one on a tie. The other one is dropped.
- `join_owned` returns `a + sep + b`, **reusing `a`'s buffer** (no new `String`, no `format!`).
- `split_parity` consumes `v` and returns `(evens, odds)`, keeping the order.

Forbidden in this exercise: `.clone()`, `.to_vec()`, `.to_owned()`, `format!`.

Question to answer in a comment at the top of your file: in `keep_longer`, when is the losing `String` freed?

---

## ex01 — borrow

| | |
|---|---|
| Turn-in | `ex01/src/lib.rs` |
| Functions | `sum`, `push_twice`, `swap_ends`, `normalize_name` |

```rust
pub fn sum(values: &[i32]) -> i64;
pub fn push_twice(v: &mut Vec<i32>, x: i32);
pub fn swap_ends(v: &mut [i32]);
pub fn normalize_name(name: &mut String);
```

- `sum` must not overflow (that's why it returns `i64`).
- `push_twice` pushes `x` two times.
- `swap_ends` swaps the first and the last element. Does nothing if there are less than 2.
- `normalize_name` trims and lowercases the name **in place**: TAP player names are case-insensitive.

```text
normalize_name("  Alice \n") -> "alice"
```

Why does `swap_ends` take `&mut [i32]` and not `&mut Vec<i32>`? What can a `&mut Vec` do that a `&mut [T]` can't?

---

## ex02 — slices

| | |
|---|---|
| Turn-in | `ex02/src/lib.rs` |
| Functions | `first_word`, `split_command`, `middle`, `longest_run` |

```rust
pub fn first_word(s: &str) -> &str;
pub fn split_command(line: &str) -> (&str, &str);
pub fn middle<T>(v: &[T]) -> &[T];
pub fn longest_run(v: &[i32]) -> &[i32];
```

None of these functions may allocate: they return views into their input.

- `first_word`: the first whitespace-separated word, or `""`.
- `split_command`: splits a TAP command line into `(verb, rest)`. The line is trimmed; `rest` keeps its inner spaces.
- `middle`: the slice without its first and last element (empty if `len <= 2`).
- `longest_run`: the longest run of equal consecutive values (the first one on a tie).

```text
split_command("  CHAT GLOBAL  hello there \n") -> ("CHAT", "GLOBAL  hello there")
split_command("LOOK")                           -> ("LOOK", "")
longest_run(&[1, 2, 2, 3, 3, 3, 2])             -> [3, 3, 3]
```

---

## ex03 — lifetimes

| | |
|---|---|
| Turn-in | `ex03/src/lib.rs` |
| Items | `longest`, `extract_quoted`, `Tokenizer` |

```rust
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str;
pub fn extract_quoted(s: &str) -> Option<&str>;

pub struct Tokenizer<'a> { /* ... */ }
impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self;
    pub fn next_token(&mut self) -> Option<&'a str>;
    pub fn rest(&self) -> &'a str;
}
```

- `longest`: the longer one, the first one on a tie.
- `extract_quoted`: the text between the first pair of `"`. `None` if there is no closing quote.
- `Tokenizer` walks a line token by token without allocating. `next_token` returns the next whitespace-separated token. `rest` returns what is left, without leading whitespace.

The tokens must stay valid **after the tokenizer is dropped** (the tests check it). Explain in a comment why `next_token` returns `Option<&'a str>` and not `Option<&str>` (what lifetime would the second one have?).

This is how TAP's server reads `TAKE rusty sword`: verb first, then the rest as the item name.
