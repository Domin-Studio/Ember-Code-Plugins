# Official plugins

One folder per plugin, named after the second half of its id (`ember.<name>` → `plugins/<name>/`). Each
folder contains:

- `plugin.toml`, matching [the manifest schema](../schemas/plugin-manifest.schema.json);
- for plugins with code: a Rust crate (`Cargo.toml`, `src/lib.rs`) built for `wasm32-unknown-unknown`
  and `wit/ember-plugin.wit`, the plugin API it's built against (a copy from Ember Code's `sdk/wit`);
  plugins that only bring language servers or formatters need just `plugin.toml`;
- `README.md`: what it does, its permissions and its settings.

| Folder | Plugin |
|---|---|
| [`discord-presence`](discord-presence) | Discord Rich Presence through the local Discord app |
| [`claude-code`](claude-code) | Runs Anthropic's Claude Code in a terminal tab |
| [`eslint`](eslint) | ESLint problems and fixes (runs the project's ESLint language server) |
| [`prettier`](prettier) | Formats with the project's Prettier |
| [`css-peek`](css-peek) | Hover / Go to Definition from HTML classes and ids to CSS rules |
| [`python`](python) | Virtual environments, Run Python File, REPL, pytest, pip, Ruff |
| [`ember-icons`](ember-icons) | File and folder icon theme (drawn by `tools/generate.py`) |
