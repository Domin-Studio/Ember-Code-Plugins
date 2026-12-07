# Rust & Cargo

- **Hover a dependency in `Cargo.toml`** to see the version `Cargo.lock` resolved it to, next to the
  requirement, where it comes from (crates.io, git, a path) and a docs.rs link. Works for
  `name = "1"`, inline tables, renamed crates (`package = "…"`), `[dependencies.name]` tables, dotted
  keys (`serde.workspace = true`) and target-specific dependencies. In a workspace, the
  `Cargo.lock` is found in a parent folder. When several versions are locked, all are listed.
- **Commands** (in a terminal tab): *Cargo: Check*, *Build*, *Build Release*, *Run*, *Test*,
  *Clippy*, *Format (cargo fmt)*, *Open Documentation*, *Update Dependencies*.

Code intelligence (completion, errors, go to definition) comes from rust-analyzer, which Ember Code
uses on its own.

## Permissions
- **Read files in the open folder** (`workspace.read`): `Cargo.toml` and `Cargo.lock`.
- **Run programs in a terminal** (`terminal.run`): `cargo`, which you see run.
- **Palette commands** (`ui.commands`).

## Build
```sh
rustup target add wasm32-unknown-unknown
ember-plugin build && ember-plugin package
```
Needs Ember Code with plugin API 0.4.
