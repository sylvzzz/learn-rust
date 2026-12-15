# Module 04 — Concurrency & TCP

> Threads, channels, shared state, sockets. The last step before TAP: a tiny multi-client chat server that speaks a subset of RFC 42TAP.

The general rules from module 03 apply (`unwrap()`/`expect()` are forbidden, **except** on `Mutex::lock()`). Only `std`: no `tokio` yet. Read The Rust Book chapter 16 and the docs of `std::net`.

Why `std` and not `tokio`? Because TAP's architecture maps one to one:

| here (std) | in TAP (tokio) |
|---|---|
| `std::thread::spawn` | `tokio::spawn` |
| `std::sync::mpsc` | `tokio::sync::mpsc` / `broadcast` |
| `Arc<Mutex<T>>` | `Arc<Mutex<T>>` (or one task that owns the state) |
| `TcpListener::accept` in a loop | `listener.accept().await` in a loop |
| `BufReader::read_line` | `AsyncBufReadExt::read_line().await` |

If you understand this module with threads, async is "only" a cheaper way to do the same.

---

## ex00 — threads

| | |
|---|---|
| Turn-in | `ex00/src/lib.rs` |
| Functions | `parallel_sum`, `spawn_and_collect` |

```rust
pub fn parallel_sum(data: &[u64], workers: usize) -> u64;
pub fn spawn_and_collect(n: usize) -> Vec<usize>;
```

- `parallel_sum` splits `data` into at most `workers` chunks and sums each one in its own thread. `workers == 0` behaves like 1. Empty data → 0. Use `std::thread::scope`: why can't a plain `thread::spawn` borrow `data`?
- `spawn_and_collect` spawns `n` threads with `thread::spawn`; thread `i` returns `i * i`. Collect the results through the `JoinHandle`s, in order.

---

## ex01 — channels

| | |
|---|---|
| Turn-in | `ex01/src/lib.rs` |
| Items | `uppercase_worker`, `fan_in`, `struct Broadcaster` |

```rust
pub fn uppercase_worker(lines: Vec<String>) -> Vec<String>;
pub fn fan_in(producers: usize, per_producer: usize) -> Vec<(usize, usize)>;

pub struct Broadcaster { subscribers: Vec<Sender<String>> }
impl Broadcaster {
    pub fn new() -> Self;
    pub fn subscribe(&mut self) -> Receiver<String>;
    pub fn broadcast(&mut self, msg: &str) -> usize;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
```

- `uppercase_worker`: one worker thread receives the lines through a channel and sends them back uppercased through a second channel. Order is kept. Don't forget to close the channel, or the worker never stops.
- `fan_in`: `producers` threads share clones of **one** `Sender`. Producer `id` sends `(id, k)` for `k` in `0..per_producer`. Return everything received, sorted.
- `Broadcaster`: every subscriber gets every message. A subscriber whose `Receiver` was dropped must be **removed** at the next broadcast, without stopping delivery to the others. `broadcast` returns how many subscribers got the message. That's the subject rule *"broadcasts continue if a client disconnects mid-send"*.

---

## ex02 — shared_state

| | |
|---|---|
| Turn-in | `ex02/src/lib.rs` |
| Items | `count_concurrently`, `struct Registry` |

```rust
pub fn count_concurrently(threads: usize, per_thread: usize) -> usize;

#[derive(Clone, Default)]
pub struct Registry { inner: Arc<Mutex<HashMap<String, String>>> } // player -> room
impl Registry {
    pub fn new() -> Self;
    pub fn join(&self, name: &str, room: &str) -> bool;
    pub fn leave(&self, name: &str) -> Option<String>;
    pub fn move_to(&self, name: &str, room: &str) -> Option<String>;
    pub fn players_in(&self, room: &str) -> Vec<String>;
    pub fn online(&self) -> usize;
}
```

- `count_concurrently`: `threads` threads increment one `Arc<Mutex<usize>>` `per_thread` times each. Returns the final value.
- `Registry` is TAP's server state in miniature. Cloning it shares the same data (that's what the `Arc` is for).
  - `join` returns `false` if the name is already taken (and changes nothing).
  - `leave` returns the room the player was in.
  - `move_to` returns the previous room, `None` if the player isn't online.
  - `players_in` is sorted.
- Every method takes `&self`, not `&mut self`. Explain in a comment how you can change data through a `&self` (interior mutability).
- Never hold the lock longer than needed. Never call another `Registry` method while holding the lock: why would that deadlock?

---

## ex03 — chat_server

| | |
|---|---|
| Turn-in | `ex03/src/lib.rs` |
| Function | `serve` |

```rust
pub fn serve(listener: TcpListener) -> std::io::Result<()>;
```

`serve` accepts clients forever, one thread per client. Lines end in `\n`. The mini-protocol is a subset of RFC 42TAP:

```text
S: OK hello proto=1                     on connect, before anything else
C: CONNECT <name>
S: OK connected                         others get: EVT GLOBAL PRESENCE ENTER <name>
S: ERR NAME_TAKEN <reason>              name already online (client may try again)
S: ERR BAD_REQUEST <reason>             anything but "CONNECT <name>" before connecting
C: CHAT <text>
S: OK                                   others get: EVT GLOBAL CHAT <name> <text>
C: WHO
S: OK <name> <name> ...                 every online name, sorted
C: QUIT
S: OK bye                               then the server closes the socket
C: <anything else>
S: ERR UNKNOWN_COMMAND <reason>
```

- The sender never receives its own `EVT`.
- When a client leaves (`QUIT` **or** the socket closes), remove it from the shared state **before** you send `EVT GLOBAL PRESENCE LEAVE <name>` to the others. That is a rule of the TAP subject.
- A client that disconnects must never crash the server, nor stop the others from getting their messages.
- `<text>` in `CHAT` keeps its inner spaces.

Test it by hand too: `cargo run` isn't possible on a lib, so write a tiny `examples/server.rs`, run `cargo run --example server`, and connect with `nc 127.0.0.1 4242` from two terminals.

Once this passes, you have every piece TAP needs. Read `the-answer-protocol/docs/subject.md` again: it should now look like a list of things you know how to do.
