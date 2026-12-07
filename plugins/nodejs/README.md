# Node.js & npm

- **Hover a dependency in `package.json`** (in `dependencies`, `devDependencies`, `peerDependencies` or
  `optionalDependencies`) to see the version installed in `node_modules` next to the range asked
  for, with the package's description, licence and homepage. Works for formatted and one-line files,
  and for `package.json` files in sub-folders.
- **Go to Definition (`F12`)** on a dependency opens its own `package.json` in `node_modules`.
- **Commands** (in a terminal tab): *npm: Install Dependencies*, *Clean Install (npm ci)*,
  *Show Outdated Packages*, *Audit Dependencies*, *Update Packages*. Your `package.json` scripts are
  already in **Terminal: Run Task**.
- **Snippets** in JavaScript and TypeScript: `express` (a server), `route`, `router`, `req`, `imp`,
  `main` (async entry point), `readfile`, `writefile`, `dotenv` (`process.loadEnvFile`), `fetchjson`,
  `exp`, `trycatch`.

## Permissions
- **Read files in the open folder** (`workspace.read`): `package.json` and `node_modules/*/package.json`.
- **Run programs in a terminal** (`terminal.run`): `npm`, which you see run.
- **Palette commands** (`ui.commands`).

## Build
```sh
rustup target add wasm32-unknown-unknown
ember-plugin build && ember-plugin package
```
Needs Ember Code with plugin API 0.5.
