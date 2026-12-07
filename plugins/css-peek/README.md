# CSS Peek

In HTML, JSX/TSX, Vue and PHP files:

- **Hover** a name inside `class="…"`, `className="…"`, `:class="…"` or `id="…"` to see the CSS rules
  that use it (up to three, with their file and line).
- **Go to Definition** (`F12`) on it jumps to the first rule.

It searches the project's stylesheets (`.css`, `.scss`, `.sass`, `.less` by default; files ignored by
`.gitignore` are skipped). Comments are ignored, and so are property values (`color: #card` isn't the
id `#card`) and longer names (`.card-title` isn't `.card`).

## Settings
In **Settings → Plugins → CSS Peek**:
- **Show rules on hover**, on by default.
- **Stylesheets**: which files to search, as a glob (default `**/*.{css,scss,sass,less}`).

## Permissions
- **Read files in the open folder** (`workspace.read`), to search the stylesheets.

## Build
```sh
rustup target add wasm32-unknown-unknown
ember-plugin build && ember-plugin package
```
Needs Ember Code with plugin API 0.3.
