# Prettier

Formats JavaScript, TypeScript, JSX/TSX, JSON, CSS, SCSS, Less, HTML, Vue, Markdown, YAML and GraphQL
with **your project's Prettier**: *Format Document* (`Shift+Alt+F`), and on save if you turn on
**Settings → Editor → Format on save**.

Prettier reads your `.prettierrc` and `.prettierignore` as usual. The document is passed with
`--stdin-filepath`, so the right parser and the config next to the file are used.

## Setup
```sh
npm install --save-dev prettier
```

Ember Code looks in the project's `node_modules/.bin` first, then on PATH, so a global
`npm install -g prettier` works too.

## Permissions
- **Run the program prettier** (`process:prettier`).

This plugin has no code of its own. It tells Ember Code to use Prettier as the formatter for these
languages. If Prettier fails (for example on a syntax error), the file is left as it was and the error
is shown. With format on save, the file is still saved.
