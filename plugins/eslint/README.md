# ESLint

Shows ESLint's problems while you type in JavaScript and TypeScript files (`.js`, `.jsx`, `.ts`, `.tsx`)
and offers its fixes as code actions (`Ctrl+.`): fix this problem, fix all auto-fixable problems,
disable a rule for a line or file, and show the rule's documentation.

It uses **your project's ESLint and configuration** (`eslint.config.js` or `.eslintrc`), run by the
ESLint language server. ESLint's problems appear next to the TypeScript server's, labelled
`(eslint: rule-name)`.

## Setup
In your project:

```sh
npm install --save-dev eslint vscode-langservers-extracted
```

`vscode-langservers-extracted` provides `vscode-eslint-language-server`, which this plugin runs. You can
also install it globally with `npm install -g vscode-langservers-extracted`. Ember Code looks in the
project's `node_modules/.bin` first, then on PATH.

## Permissions
- **Run the program vscode-eslint-language-server** (`process:vscode-eslint-language-server`).

This plugin has no code of its own. It tells Ember Code which program to run and the settings to
answer it with.
