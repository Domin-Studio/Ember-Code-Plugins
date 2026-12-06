# Claude Code

Adds **Claude Code: Open Claude Code** to the command palette. It runs Anthropic's
[Claude Code](https://claude.com/claude-code) (the `claude` program you installed) in an Ember Code
terminal tab in the open folder.

Sign-in happens inside Claude Code with your Claude account. Neither this plugin nor Ember Code sees or
stores credentials, and the plugin doesn't change how Claude Code works or what your plan allows.

## Permissions
- **Run commands in a terminal** (`terminal.run`): opens the terminal tab running `claude`.
- **Add commands to the command palette** (`ui.commands`).

## Setup
Install Claude Code (see [claude.com/claude-code](https://claude.com/claude-code)). If `claude` isn't on
your PATH, point the plugin at it:

```toml
[plugins."ember.claude-code"]
program = "C:/Users/me/AppData/Roaming/npm/claude.cmd"
```

## Build
```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/claude_code.wasm plugin.wasm
```
or `ember-plugin build && ember-plugin package` with the Ember Code plugin tool. Needs Ember Code with
plugin API 0.2.
