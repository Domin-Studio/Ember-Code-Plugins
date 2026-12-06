# Ember Icons

A colourful file and folder icon theme for Ember Code:

- **Files:** a coloured badge with the file type's letters (`TS`, `PY`, `RS`, `CSS`, …) or a glyph
  (`{}` for JSON, `<>` for HTML and XML, a picture for images, a lock for lock files, a gear for
  config files, a branch for Git files). Well-known files such as `package.json`, `Cargo.toml`,
  `tsconfig.json`, `Dockerfile`, `.env`, ESLint and Prettier configs get their own badge.
- **Folders:** coloured and marked by purpose: source (`src`, `lib`, `crates`), tests, docs,
  dependencies (`node_modules`, `.venv`), Git, assets, build output (`dist`, `target`), config,
  scripts, components, public, examples and plugins. Each has an open and a closed version.

Pick it in **Settings → Workbench → File icon theme → Ember Icons** (needs Ember Code with icon
themes, Domin-Studio/Ember-Code#46).

89 icons cover about 120 extensions, 57 file names and 63 folder names.

## Editing the set
Every icon is drawn by [`tools/generate.py`](tools/generate.py): a small stroke font for the badge
letters, and simple shapes for glyphs and folders. No artwork is taken from other icon sets, and
there are no third-party logos. To add a file type, add a line such as

```python
add_badge("elixir", "EX", "#6E4A7E", ["ex", "exs"])
```

and run `python tools/generate.py`. It rewrites `icons/` and the generated part of `plugin.toml`, and
writes `preview.html` for checking the set by eye.

## Permissions
None. The plugin has no code, only icons.
