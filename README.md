# Rust Mini-Piscine — road to TAP

A 42-style mini piscine to learn the Rust foundations needed for **TAP (The Answer Protocol)**, the 42 Common Core project where you build a multiplayer text adventure: an async TCP server, a CLI client and a GUI client speaking a line-based protocol (RFC 42TAP).

5 modules, 20 exercises, 100+ tests. Standard library only.

| Module | Topic | You leave with |
|---|---|---|
| [module00](module00/subject.md) | First steps: types, functions, control flow, strings, overflow | the TAP handshake and HP / combat math |
| [module01](module01/subject.md) | Ownership, borrowing, slices, lifetimes | a zero-copy tokenizer for command lines |
| [module02](module02/subject.md) | Structs, enums, `match`, traits | `Player`, `Direction`, `Command`, describable world objects |
| [module03](module03/subject.md) | `Result`, custom errors, `HashMap`, iterators | the RFC 42TAP line parser, an inventory, world graph validation |
| [module04](module04/subject.md) | Threads, channels, `Arc<Mutex<T>>`, `std::net` | a multi-client TCP chat server speaking a subset of 42TAP |

## Setup

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # installs cargo, clippy, rustfmt
```

## How it works

Each exercise is a library crate: `moduleNN/exNN/src/lib.rs` holds the signatures with `todo!()` bodies, `tests/` holds the tests. Read the module's `subject.md`, replace the `todo!()`s, make the tests pass.

```sh
make test E=m00_ex00   # one exercise
make test M=00         # one module
make test              # everything
make lint M=00         # clippy, warnings are errors
make fmt               # rustfmt check
```

An exercise is validated when `make test` **and** `make lint` pass, and you can explain every line (the TAP evaluation includes a live modification).

## Rules

- Never edit `tests/`. Keep the given public signatures.
- No external crates. No `unsafe`.
- From module03: no `unwrap()`, `expect()` or `panic!` in `src/` (except `Mutex::lock()` in module04).
- A panic is a failed exercise, like a segfault.
- Each subject asks a few questions: answer them in a comment in your file.

## Resources

- [The Rust Book](https://doc.rust-lang.org/book/), [Rust by Example](https://doc.rust-lang.org/rust-by-example/), [std docs](https://doc.rust-lang.org/std/)
- After module04: the [Tokio tutorial](https://tokio.rs/tokio/tutorial) maps everything from threads to async tasks.
