# CMake

Build C and C++ projects that have a `CMakeLists.txt`, from the command palette. Each command runs
in a terminal tab:

- **CMake: Configure**: `cmake -S . -B build -DCMAKE_BUILD_TYPE=Debug` (plus `-G` when set).
- **CMake: Build**: `cmake --build build --config Debug`.
- **CMake: Build and Run**: builds, then runs the project's `add_executable` target from where the
  generator put it (`build/Debug/app.exe` for Visual Studio, `build/app` for Ninja and Makefiles).
- **CMake: Run Tests (ctest)**: `ctest --test-dir build -C Debug --output-on-failure`.
- **CMake: Clean**.

The status bar shows the build type while a CMake project is open. Snippets for `CMakeLists.txt`:
`project`, `library`, `link`, `warnings`, `fetchcontent`, `tests`.

## Settings
In **Settings → Plugins → CMake**: build type (Debug, Release, RelWithDebInfo, MinSizeRel), build
folder (default `build`) and generator (empty for CMake's default; Visual Studio on Windows).

CMake and a compiler must be installed (on Windows, Visual Studio or its Build Tools). Code
intelligence for C and C++ comes from clangd, which Ember Code uses when it is on PATH.

## Permissions
- **Read files in the open folder** (`workspace.read`): `CMakeLists.txt`.
- **Run programs in a terminal** (`terminal.run`): `cmake`, `ctest`, and PowerShell or `sh` for
  Build and Run.
- **Palette commands** and **status bar**.

Needs Ember Code with plugin API 0.5.
