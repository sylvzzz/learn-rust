# Module 03 — Errors, Collections & Iterators

> `Result`, `?`, custom error types, `HashMap`, iterator chains. This is the module where you write TAP's protocol parser for real.

The general rules from module 00 apply, plus: **`unwrap()`, `expect()` and `panic!` are forbidden in `src/`**. Every failure is a value. Read The Rust Book chapters 8, 9 and 13.

---

## ex00 — errors

| | |
|---|---|
| Turn-in | `ex00/src/lib.rs` |
| Items | `enum ParseError` + `Display` + `Error`, `parse_hp`, `parse_pair`, `sum_hp` |

```rust
pub enum ParseError { Empty, MissingSeparator, NotANumber(String), OutOfRange(u32) }
pub fn parse_hp(s: &str) -> Result<u32, ParseError>;
pub fn parse_pair(s: &str) -> Result<(String, u32), ParseError>;
pub fn sum_hp(list: &str) -> Result<u32, ParseError>;
```

- `parse_hp` trims its input. Empty → `Empty`. Not a valid `u32` → `NotANumber(<trimmed input>)`. Bigger than `MAX_HP` (100) → `OutOfRange(n)`.
- `parse_pair` reads `name=hp`, e.g. `alice=80`. No `=` → `MissingSeparator`. Empty name → `Empty`. The hp goes through `parse_hp`.
- `sum_hp` adds a comma-separated list of hp values. The first error wins.
- `Display`: `empty input`, `missing '='`, `not a number: <s>`, `out of range: <n>`.
- `ParseError` must implement `std::error::Error`.

Use `?` and `map_err`. `sum_hp` must be written **without a loop**: an iterator of `Result`s can be collected (or summed) into a `Result`.

---

## ex01 — protocol

| | |
|---|---|
| Turn-in | `ex01/src/lib.rs` |
| Items | `enum ServerMessage`, `enum ProtoError`, `parse_line`, `ServerMessage::to_line` |

The client side of RFC 42TAP: parse every line the server sends.

```rust
pub enum ServerMessage {
    Ok(String),
    Err { code: String, reason: String },
    Evt { scope: String, kind: String, args: Vec<String> },
}
pub enum ProtoError { EmptyLine, UnknownPrefix(String), MissingField(&'static str) }
pub fn parse_line(line: &str) -> Result<ServerMessage, ProtoError>;
```

Grammar (one message per line, `\n` or `\r\n` at the end is removed first):

```text
OK [payload]               payload = everything after "OK " exactly as it is (can be JSON)
ERR <CODE> <reason...>     reason  = everything after the code
EVT <SCOPE> <TYPE> [args]  args    = whitespace-separated tokens
```

- Empty line → `EmptyLine`. First token is not `OK`/`ERR`/`EVT` (case sensitive) → `UnknownPrefix(token)`.
- Missing pieces → `MissingField("code")`, `MissingField("reason")`, `MissingField("scope")`, `MissingField("type")`.
- `to_line` does the opposite (no `\n`): `OK`, `OK room=loc.bakery`, `ERR NOT_FOUND no such item`, `EVT ROOM PRESENCE ENTER alice`.
- `ProtoError` implements `Display` and `std::error::Error`.

```text
"OK room=loc.bakery\n"            -> Ok("room=loc.bakery")
"EVT GLOBAL CHAT alice Hello all" -> Evt { scope: "GLOBAL", kind: "CHAT", args: ["alice", "Hello", "all"] }
"OKAY"                            -> Err(UnknownPrefix("OKAY"))
```

---

## ex02 — inventory

| | |
|---|---|
| Turn-in | `ex02/src/lib.rs` |
| Items | `enum InventoryError` + `Display`, `struct Inventory` |

```rust
pub struct Inventory { items: HashMap<String, u32> }
impl Inventory {
    pub fn new() -> Self;
    pub fn add(&mut self, item: &str, qty: u32) -> Result<u32, InventoryError>;
    pub fn remove(&mut self, item: &str, qty: u32) -> Result<u32, InventoryError>;
    pub fn count(&self, item: &str) -> u32;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn items(&self) -> Vec<(&str, u32)>;
    pub fn transfer(&mut self, to: &mut Inventory, item: &str, qty: u32) -> Result<(), InventoryError>;
}
```

- `add` returns the new count. `qty == 0` → `ZeroQuantity` (for `remove` too). Overflow → saturate.
- `remove` returns what is left. Unknown item → `NotFound(item)`. Not enough → `NotEnough { item, have, wanted }`. An item that reaches 0 disappears from the map.
- `len` counts distinct items. `items` is sorted by name.
- `transfer` is **atomic**: if it fails, neither inventory changes.
- `Display`: `no such item: <item>`, `not enough <item>: have <have>, wanted <wanted>`, `quantity must be positive`.

Use the `entry` API at least once.

---

## ex03 — iterators

| | |
|---|---|
| Turn-in | `ex03/src/lib.rs` |
| Functions | `word_freq`, `top_players`, `group_by_len`, `reachable` |

```rust
pub fn word_freq(text: &str) -> Vec<(String, usize)>;
pub fn top_players(scores: &[(&str, u32)], n: usize) -> Vec<String>;
pub fn group_by_len(words: &[&str]) -> BTreeMap<usize, Vec<String>>;
pub fn reachable(exits: &HashMap<&str, Vec<&str>>, start: &str) -> BTreeSet<String>;
```

- `word_freq`: words are whitespace-separated, lowercased, with non-alphanumeric characters trimmed from both ends (`"Hello,"` → `hello`); empty words are dropped. Sorted by count (high first), then by word.
- `top_players`: the `n` best names, by score (high first), then by name.
- `group_by_len`: groups words by their length in **characters** (not bytes), order of appearance kept.
- `reachable`: every room you can walk to from `start` (including `start`), following exits. Exits to rooms that don't exist in the map are ignored. Unknown `start` → empty set. The world has loops: don't walk forever. This is what TAP's server does when it validates `world.json`.

**No `for` or `while` in the first three functions**: only iterator adaptors (`map`, `filter`, `fold`, `collect`, `sort_by`...). `reachable` may use a loop (BFS with a `VecDeque`).
