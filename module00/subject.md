# Module 00 — First Steps

> Variables, types, functions, control flow, `String` vs `&str`, integer overflow.

## General rules (apply to every module)

- Each exercise is a library crate: write your code in `exNN/src/lib.rs`. Do **not** touch `tests/`.
- Keep the given public signatures. You may add private helpers.
- Only the standard library. No external crates.
- `unsafe` is forbidden (the workspace forbids it anyway).
- Your code must pass `make test E=m00_exNN` **and** `make lint E=m00_exNN` (clippy, warnings = errors).
- Run `cargo fmt` before you consider an exercise done.
- From module 03 on, `unwrap()` and `expect()` are forbidden in `src/` (except on `Mutex::lock()` in module 04).
- A crash (`panic!`, overflow in debug builds, index out of bounds) counts as a failed exercise, exactly like a segfault at 42.

Recommended reading: [The Rust Book](https://doc.rust-lang.org/book/) chapters 1–3.

---

## ex00 — hello

| | |
|---|---|
| Turn-in | `ex00/src/lib.rs` |
| Functions | `greet`, `handshake` |

```rust
pub fn greet(name: &str) -> String;
pub fn handshake(proto: u32) -> String;
```

- `greet` returns `"Hello, <name>!"`. The name is trimmed first. An empty (or whitespace only) name gives `"Hello, stranger!"`.
- `handshake` returns the TAP greeting the server sends to every new socket: `"OK hello proto=<proto>"`.

```text
greet("alice")    -> "Hello, alice!"
greet("  bob \n") -> "Hello, bob!"
greet("   ")      -> "Hello, stranger!"
handshake(1)      -> "OK hello proto=1"
```

Hint: `format!`, `str::trim`, `str::is_empty`.

---

## ex01 — numbers

| | |
|---|---|
| Turn-in | `ex01/src/lib.rs` |
| Functions | `fizz_buzz`, `collatz_steps`, `is_prime` |

```rust
pub fn fizz_buzz(n: u32) -> String;
pub fn collatz_steps(n: u64) -> Option<u32>;
pub fn is_prime(n: u32) -> bool;
```

- `fizz_buzz`: `"FizzBuzz"` if `n` is a multiple of 3 and 5, `"Fizz"` for 3, `"Buzz"` for 5, else the number as text.
- `collatz_steps`: how many steps until `n` reaches 1 (even → `n / 2`, odd → `3n + 1`). `0` has no answer: return `None`. `1` takes 0 steps.
- `is_prime`: must be fast for every `u32`, including `4_294_967_291`. Careful: `i * i` can overflow a `u32`.

```text
fizz_buzz(15)    -> "FizzBuzz"
collatz_steps(6) -> Some(8)
collatz_steps(0) -> None
is_prime(97)     -> true
```

Hint: `match` on a tuple `(n % 3, n % 5)`, `Option`, `u64` for the square.

---

## ex02 — strings

| | |
|---|---|
| Turn-in | `ex02/src/lib.rs` |
| Functions | `is_palindrome`, `caesar`, `count_words` |

```rust
pub fn is_palindrome(s: &str) -> bool;
pub fn caesar(s: &str, shift: i32) -> String;
pub fn count_words(s: &str) -> usize;
```

- `is_palindrome` ignores everything that is not alphanumeric and ignores case. An empty string is a palindrome.
- `caesar` rotates ASCII letters only, keeps their case, leaves every other character (including `ç`, `ã`...) as it is. `shift` can be negative or bigger than 26.
- `count_words` counts whitespace-separated words.

```text
is_palindrome("A man, a plan, a canal: Panama") -> true
caesar("Hello, World!", 3) -> "Khoor, Zruog!"
caesar("abc", -1)          -> "zab"
count_words("  CHAT  GLOBAL hi \n") -> 3
```

Why can't you write `s[i]` on a `&str`? Find out before you start. Hint: `chars()`, `rem_euclid`.

---

## ex03 — hit_points

| | |
|---|---|
| Turn-in | `ex03/src/lib.rs` |
| Functions | `apply_damage`, `heal`, `respawn_hp`, `fight` |

The first piece of TAP's combat system.

```rust
pub const MAX_HP: u32 = 100;
pub fn apply_damage(hp: u32, dmg: u32) -> u32;
pub fn heal(hp: u32, amount: u32, max: u32) -> u32;
pub fn respawn_hp(max: u32) -> u32;
pub fn fight(player_hp: u32, enemy_hp: u32, player_dmg: u32, enemy_dmg: u32) -> Option<(u32, u32, u32)>;
```

- `apply_damage` never goes below 0. `heal` never goes above `max` and never overflows.
- `respawn_hp` is half of `max`, rounded down (the player comes back weaker).
- `fight` simulates turn-based combat. Each round the player attacks first. If the enemy reaches 0 HP the fight ends. Otherwise the enemy counter-attacks; if the player reaches 0 the fight ends. Return `Some((rounds, player_hp, enemy_hp))`, where `rounds` is the number of player attacks. If nobody can ever hurt anyone (both damages 0) return `None`.

```text
apply_damage(10, 25)      -> 0
heal(95, 10, 100)         -> 100
fight(100, 30, 10, 5)     -> Some((3, 90, 0))
fight(10, 100, 1, 6)      -> Some((2, 0, 98))
fight(5, 5, 0, 0)         -> None
```

Hint: `saturating_sub`, `saturating_add`, `loop` with `break value`.
