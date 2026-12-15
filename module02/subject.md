# Module 02 — Structs, Enums, Pattern Matching & Traits

> Modelling TAP's world with types: players, directions, commands, describable things. If the type is right, half the bugs can't be written.

The general rules from module 00 apply. Read The Rust Book chapters 5, 6 and 10.1–10.2.

---

## ex00 — player

| | |
|---|---|
| Turn-in | `ex00/src/lib.rs` |
| Items | `struct Player`, `impl Display for Player` |

```rust
pub struct Player { /* private fields */ }
impl Player {
    pub const START_HP: u32 = 100;
    pub fn new(name: &str) -> Self;
    pub fn name(&self) -> &str;
    pub fn hp(&self) -> u32;
    pub fn max_hp(&self) -> u32;
    pub fn take_damage(&mut self, dmg: u32);
    pub fn heal(&mut self, amount: u32);
    pub fn is_alive(&self) -> bool;
    pub fn respawn(&mut self);
}
```

- A new player starts with `START_HP` HP, which is also its `max_hp`.
- HP never goes below 0 nor above `max_hp`.
- `respawn` sets HP to half of `max_hp` (TAP respawns players weaker).
- Display: `alice [100/100 HP]`, or `alice [0/100 HP] (dead)` when HP is 0.

The fields are private: why is that better than `pub hp: u32` here?

---

## ex01 — direction

| | |
|---|---|
| Turn-in | `ex01/src/lib.rs` |
| Items | `enum Direction` and its methods, `impl Display` |

```rust
pub enum Direction { North, South, East, West, Up, Down }
impl Direction {
    pub fn parse(s: &str) -> Option<Direction>;
    pub fn opposite(self) -> Direction;
    pub fn all() -> [Direction; 6];
}
```

- `parse` trims, ignores case and accepts full names (`north`) and short ones (`n`, `s`, `e`, `w`, `u`, `d`).
- `all` returns them in declaration order.
- Display prints the lowercase full name (`north`).

No `if`/`else` chains: use `match`.

---

## ex02 — command

| | |
|---|---|
| Turn-in | `ex02/src/lib.rs` |
| Items | `enum Channel`, `enum Command` and their methods |

The client side of TAP builds these and sends them as lines.

```rust
pub enum Channel { Global, Room, Group }
pub enum Command {
    Connect { name: String },
    Look,
    Move(String),
    Chat { channel: Channel, text: String },
    Take(String),
    Drop(String),
    Attack(String),
    Who,
    Quit,
}
```

Methods to write:

- `Channel::as_str(self) -> &'static str` → `"GLOBAL"`, `"ROOM"`, `"GROUP"`.
- `Command::verb(&self) -> &'static str` → `"CONNECT"`, `"LOOK"`, ...
- `Command::to_line(&self) -> String` → the RFC line, without `\n`: `CONNECT alice`, `CHAT GLOBAL hello everyone`, `MOVE north`, `LOOK`.
- `Command::changes_world(&self) -> bool` → true for `Move`, `Take`, `Drop`, `Attack`.
- `Command::is_social(&self) -> bool` → true for `Chat` and `Who`.

Your `match` expressions must be **exhaustive without a `_` arm**, so that adding a new command later makes the compiler show you every place to update.

---

## ex03 — traits

| | |
|---|---|
| Turn-in | `ex03/src/lib.rs` |
| Items | `trait Describe`, its impls, `describe_all`, `longest_description` |

```rust
pub trait Describe {
    fn name(&self) -> String;
    fn describe(&self) -> String;
    fn headline(&self) -> String { /* default */ }
}
pub fn describe_all<T: Describe>(things: &[T]) -> Vec<String>;
pub fn longest_description(things: &[&dyn Describe]) -> Option<String>;
```

Implement `Describe` for the given `Item`, `Npc` and `Room`:

| type | `describe()` |
|---|---|
| `Item` | `Rusty Sword (item.sword, 3kg)` |
| `Npc` enemy | `Bandit, an enemy with 30 HP` |
| `Npc` dialogue | `Guard, who likes to talk` |
| `Npc` quest giver | `Elder, who has a quest for you` |
| `Room` | `Bakery. Exits: north, west` or `Bakery. Exits: none` |

- `name()` is the display name.
- `headline()` is a **default method**: `== RUSTY SWORD ==`. Write it once, in the trait.
- `describe_all` uses static dispatch (generics), `longest_description` uses dynamic dispatch (`dyn`). First one on a tie, `None` if empty.

Explain in a comment the difference between `&[T]` with `T: Describe` and `&[&dyn Describe]`: which one can mix items and NPCs in the same slice?
