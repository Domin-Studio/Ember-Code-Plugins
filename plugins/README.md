# Official plugins

One folder per plugin, named after the second half of its id (`ember.<name>` → `plugins/<name>/`). Each
folder contains:

- `plugin.toml`, matching [the manifest schema](../schemas/plugin-manifest.schema.json);
- a Rust crate (`Cargo.toml`, `src/lib.rs`) built for `wasm32-unknown-unknown`;
- `wit/ember-plugin.wit`, the plugin API it's built against (a copy from Ember Code's `sdk/wit`);
- `README.md`: what it does, its permissions and its settings.

| Folder | Plugin |
|---|---|
| [`discord-presence`](discord-presence) | Discord Rich Presence through the local Discord app |
| [`claude-code`](claude-code) | Runs Anthropic's Claude Code in a terminal tab |
