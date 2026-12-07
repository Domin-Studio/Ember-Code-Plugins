# Python

Python support on top of what Ember Code has built in (the **Pyright** language server for
completions, hover, go to definition and type errors, and **debugpy** in Run and Debug).

- **Virtual environments:** uses the project's `.venv`, `venv` or `env` (found from its `pyvenv.cfg`,
  on Windows and Unix). Otherwise it uses the interpreter set in **Settings → Plugins → Python**, or
  `python` from PATH. The status bar shows which one, for example `Python: .venv`.
- **Commands** (command palette, `Ctrl+Shift+P`), each run in a terminal tab:
  - *Python: Run Python File in Terminal*
  - *Python: Start REPL*
  - *Python: Run Tests (pytest)*
  - *Python: Create Virtual Environment (.venv)*
  - *Python: Install Requirements (requirements.txt)*
  - *Python: Show Interpreter*
- **Ruff:** if `ruff` is installed (`pip install ruff`, in the project's environment or globally), its
  lint problems and fixes appear next to Pyright's. Without it, nothing changes.

Tip: for Pyright to see packages installed in `.venv`, add a `pyrightconfig.json` with
`{ "venvPath": ".", "venv": ".venv" }`.

## Permissions
- **Read files in the open folder** (`workspace.read`): finds the virtual environment and
  `requirements.txt`.
- **Add commands to the command palette** (`ui.commands`) and **show text in the status bar**
  (`ui.statusbar`).
- **Run commands in a terminal** (`terminal.run`): the commands above run Python in a terminal tab you
  can see.
- **Run the program ruff** (`process:ruff`): the optional Ruff language server.

## Build
```sh
rustup target add wasm32-unknown-unknown
ember-plugin build && ember-plugin package
```
Needs Ember Code with plugin API 0.3.
