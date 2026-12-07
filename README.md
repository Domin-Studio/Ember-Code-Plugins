<p align="center"><img src="https://raw.githubusercontent.com/Domin-Studio/Ember-Code/main/assets/brand/ember-icon.svg" width="96" alt="Ember Code logo"></p>

<h1 align="center">Ember Code Plugins</h1>
<p align="center">The official plugin catalogue for <a href="https://github.com/Domin-Studio/Ember-Code">Ember Code</a>.</p>

> **Status:** the plugin runtime works (plugin API 0.2). The first official plugins are in [`plugins/`](plugins/); the registry stays empty until they're signed and released.

## What's here

| Path | Purpose |
|---|---|
| [`registry/index.json`](registry/index.json) | **Source of truth** for the in-app marketplace: every official plugin version with its download URL, SHA-256, signature and permissions |
| [`schemas/plugin-manifest.schema.json`](schemas/plugin-manifest.schema.json) | Specification of `plugin.toml` |
| [`schemas/registry-index.schema.json`](schemas/registry-index.schema.json) | Specification of the registry index |
| [`plugins/`](plugins/) | Source of official plugins, one folder per plugin (`plugins/<name>/plugin.toml`) |

## How the marketplace works

- Ember Code downloads `registry/index.json` over HTTPS, caches it, and works fully offline without it.
- Packages (`.ember-plugin`) are attached to **GitHub Releases of this repository**. Everything stays on GitHub.
- Every package is checked against its SHA-256. Official packages are also checked against an ed25519 signature from a key pinned in Ember Code.
- **You aren't limited to this catalogue.** Ember Code can sideload plugins from a local `.ember-plugin` file, a folder, a Git repository or a direct URL. Sideloaded plugins are clearly labelled and always show their permissions before they run.

## Official plugins

| Plugin | Id | Category | Permissions | Status |
|---|---|---|---|---|
| [Discord Presence](plugins/discord-presence) | `ember.discord-presence` | social | `ipc:discord`, `workspace.read` | source ready, not yet released |
| [Claude Code](plugins/claude-code) | `ember.claude-code` | ai | `terminal.run`, `ui.commands` | source ready, not yet released |
| [ESLint](plugins/eslint) | `ember.eslint` | linting | `process:vscode-eslint-language-server` | ready, not yet released |
| [Prettier](plugins/prettier) | `ember.prettier` | formatting | `process:prettier` | ready, not yet released |
| [CSS Peek](plugins/css-peek) | `ember.css-peek` | productivity | `workspace.read` | ready, not yet released |
| [Python](plugins/python) | `ember.python` | languages, testing | `workspace.read`, `ui.commands`, `ui.statusbar`, `terminal.run`, `process:ruff` | ready, not yet released |
| [Ember Icons](plugins/ember-icons) | `ember.ember-icons` | icons | none | ready, not yet released |
| [Todo Tree](plugins/todo-tree) | `ember.todo-tree` | productivity | `workspace.read`, `ui.commands`, `ui.statusbar` | ready, not yet released (needs Ember plugin API 0.4) |
| [Code Runner](plugins/code-runner) | `ember.code-runner` | productivity, languages | `workspace.read`, `ui.commands`, `terminal.run` | ready, not yet released (needs Ember plugin API 0.4) |
| [Node.js & npm](plugins/nodejs) | `ember.nodejs` | languages, productivity | `workspace.read`, `ui.commands`, `terminal.run` | ready, not yet released (plugin API 0.5) |
| [discord.js Snippets](plugins/discordjs) | `ember.discordjs` | languages, productivity | none | ready, not yet released (plugin API 0.5) |
| [EJS](plugins/ejs) | `ember.ejs` | languages, productivity | none | ready, not yet released (plugin API 0.5) |
| [HTML & CSS Snippets](plugins/html-css) | `ember.html-css` | languages, productivity | none | ready, not yet released (plugin API 0.5) |
| [Rust & Cargo](plugins/rust-cargo) | `ember.rust-cargo` | languages, productivity | `workspace.read`, `ui.commands`, `terminal.run` | ready, not yet released |
| [CMake](plugins/cmake) | `ember.cmake` | languages, productivity | `workspace.read`, `ui.commands`, `ui.statusbar`, `terminal.run` | ready, not yet released (plugin API 0.5) |
| [PHP](plugins/php) | `ember.php` | languages, productivity | `workspace.read`, `ui.commands`, `terminal.run` | unit-tested only, not yet released (plugin API 0.5) |
| [MySQL](plugins/mysql) | `ember.mysql` | databases | `workspace.read`, `ui.commands`, `terminal.run` | unit-tested only, not yet released (plugin API 0.5) |

Plugins with code build for `wasm32-unknown-unknown`; ESLint and Prettier are manifest-only (`ember-plugin build && ember-plugin package` with the
Ember Code plugin tool). CI builds and tests every plugin on each pull request.

## Contributing

Every pull request is validated against the schemas by CI. Changes to `registry/index.json` are made only by the release process after a maintainer approves a plugin release.

## License

MIT OR Apache-2.0, unless a plugin folder states otherwise.
