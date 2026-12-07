# Todo Tree

Finds `TODO`, `FIXME`, `HACK`, `XXX` and `BUG` in comments and lists them:

- **Todo Tree: List Tags in Folder** searches the open folder. Choose a line in the list to open the
  file there; type to filter.
- **Todo Tree: List Tags in Current File** does the same for the active file.
- The status bar shows how many tags the active file has.

A tag counts when it starts a comment (`//`, `#`, `/* */`, ` * `, `<!-- -->`, `--`, `;`, `%`) and stands as a
whole word followed by `:`, `(`, `!`, a space or the end of the line. So `// TODO: x` and `# FIXME(ana)`
are found, but `let todo = 1`, `"TODO"` in a string and `// TODOS` are not. Tags are case-sensitive.

It reads at most 2000 files per search, skipping `.gitignore`d files and files over 1 MB.

## Settings
In **Settings → Plugins → Todo Tree**:
- **Tags**: comma-separated, default `TODO,FIXME,HACK,XXX,BUG`.
- **Files**: a glob, default `**/*`.

## Permissions
- **Read files in the open folder** (`workspace.read`), to search them.
- **Palette commands** (`ui.commands`) and **status bar** (`ui.statusbar`).

## Build
```sh
rustup target add wasm32-unknown-unknown
ember-plugin build && ember-plugin package
```
Needs Ember Code with plugin API 0.4.
