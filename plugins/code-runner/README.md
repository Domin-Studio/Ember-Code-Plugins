# Code Runner

**Code Runner: Run Code** runs the active file in a terminal tab, from the open folder. The tab stays
after the program ends, so you can read the output; Enter closes it.

| Files | Runs |
|---|---|
| `.py` | `python -u` (`python3` on macOS and Linux) |
| `.js` `.mjs` `.cjs` · `.ts` | `node` · `npx tsx` |
| `.go` | `go run` |
| `.java` | `java File.java` (Java 11+ runs a single source file) |
| `.rs` | `cargo run` in a Cargo project, otherwise `rustc` then the program |
| `.c` · `.cpp` `.cc` `.cxx` | `gcc` · `g++ -std=c++17`, then the program (built next to the source) |
| `.rb` `.php` `.pl` `.lua` `.r` `.jl` `.swift` `.dart` `.groovy` `.hs` `.ex(s)` `.kts` `.fsx` | `ruby`, `php`, `perl`, `lua`, `Rscript`, `julia`, `swift`, `dart run`, `groovy`, `runghc`, `elixir`, `kotlinc -script`, `dotnet fsi` |
| `.sh` · `.ps1` · `.bat` `.cmd` | `bash` · PowerShell · `cmd /c` (Windows) |

Build-then-run lines go through PowerShell on Windows and `sh` elsewhere. The tools themselves must be
installed and on PATH. Code Runner runs the file **as saved**, so save first.

## Settings
In **Settings → Plugins → Code Runner**:
- **Custom command**: used for every file instead of the table above, in the platform shell.
  `$file` (`src/app.py`), `$fileName` (`app.py`), `$fileNoExt` (`src/app`) and `$dir` (`src`) are filled in.

## Permissions
- **Read files in the open folder** (`workspace.read`), to tell a Cargo project from a lone `.rs` file.
- **Run programs in a terminal** (`terminal.run`); you see every program it starts.
- **Palette commands** (`ui.commands`).

## Build
```sh
rustup target add wasm32-unknown-unknown
ember-plugin build && ember-plugin package
```
Needs Ember Code with plugin API 0.4.
