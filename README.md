# rust-learning

My projects and exercises from learning Rust, mostly following
[The Rust Programming Language](https://doc.rust-lang.org/book/) book.

All projects live in a single [Cargo workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html),
so they share one `Cargo.lock` and one `target/` directory.

## Projects

| Project | Book chapter | Description |
| --- | --- | --- |
| [`hello_cargo`](hello_cargo/) | Ch. 1 – Getting Started | First Cargo project, prints "Hello, world!" |
| [`guessing_game`](guessing_game/) | Ch. 2 – Guessing Game | Interactive number guessing game (input, `rand` crate) |

## Running a project

From the repository root:

```sh
cargo run -p hello_cargo
cargo run -p guessing_game
```

## Adding a new project

```sh
cargo new <project_name>
```

Cargo adds it to `members` in the root `Cargo.toml` automatically (check it's there).
