//! CMake for Ember Code.
//!
//! Configure, build, run, test and clean a CMake project from the command
//! palette, each in a terminal tab. The build folder, build type and
//! generator come from Settings → Plugins → CMake. The status bar shows the
//! build type while a CMake project is open.

wit_bindgen::generate!({
    world: "extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::plugin::{Command, Guest};

struct CMake;

#[derive(Debug, PartialEq)]
struct Options {
    build_dir: String,
    build_type: String,
    generator: String,
}

impl Options {
    fn from(get: impl Fn(&str) -> Option<String>) -> Self {
        let get = |k: &str, default: &str| {
            get(k)
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| default.into())
        };
        Options {
            build_dir: get("build_dir", "build")
                .trim_end_matches(['/', '\\'])
                .to_string(),
            build_type: get("build_type", "Debug"),
            generator: get("generator", ""),
        }
    }
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn configure(o: &Options) -> Vec<String> {
    let mut a = args(&[
        "-S",
        ".",
        "-B",
        &o.build_dir,
        &format!("-DCMAKE_BUILD_TYPE={}", o.build_type),
    ]);
    if !o.generator.is_empty() {
        a.extend(args(&["-G", &o.generator]));
    }
    a
}

/// `--config` matters for multi-config generators (Visual Studio, Ninja Multi-Config).
fn build(o: &Options) -> Vec<String> {
    args(&["--build", &o.build_dir, "--config", &o.build_type])
}

fn test(o: &Options) -> Vec<String> {
    args(&[
        "--test-dir",
        &o.build_dir,
        "-C",
        &o.build_type,
        "--output-on-failure",
    ])
}

fn clean(o: &Options) -> Vec<String> {
    args(&[
        "--build",
        &o.build_dir,
        "--config",
        &o.build_type,
        "--target",
        "clean",
    ])
}

/// Executable targets: `add_executable(name …)` in CMakeLists.txt (not imported or aliased ones).
fn executables(cmakelists: &str) -> Vec<String> {
    let mut out = Vec::new();
    let lower = cmakelists.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find("add_executable") {
        let at = from + i + "add_executable".len();
        from = at;
        let Some(rest) = cmakelists[at..].trim_start().strip_prefix('(') else {
            continue;
        };
        let words: Vec<&str> = rest
            .split(|c: char| c.is_whitespace() || c == ')')
            .filter(|w| !w.is_empty())
            .collect();
        if let Some(name) = words.first()
            && !words
                .iter()
                .take(2)
                .any(|w| *w == "IMPORTED" || *w == "ALIAS")
            && !name.starts_with('$')
        {
            out.push(name.to_string());
        }
    }
    out
}

/// Build, then run `target` from wherever the generator put it, in the platform shell.
fn build_and_run(o: &Options, target: &str, platform: &str) -> (String, Vec<String>) {
    let dir = &o.build_dir;
    let config = &o.build_type;
    if platform == "windows" {
        let line = format!(
            "cmake --build '{dir}' --config {config}; if ($?) {{ $exe = @('{dir}/{config}/{target}.exe', '{dir}/{target}.exe') | Where-Object {{ Test-Path $_ }} | Select-Object -First 1; if ($exe) {{ & $exe }} else {{ Write-Error 'Built, but {target}.exe was not found in {dir}' }} }}"
        );
        (
            "powershell".into(),
            args(&["-NoProfile", "-Command", &line]),
        )
    } else {
        let line = format!(
            "cmake --build '{dir}' --config {config} && for exe in '{dir}/{config}/{target}' '{dir}/{target}'; do if [ -x \"$exe\" ]; then exec \"$exe\"; fi; done; echo 'Built, but {target} was not found in {dir}' >&2; exit 1"
        );
        ("sh".into(), args(&["-c", &line]))
    }
}

fn options() -> Options {
    Options::from(integrations::get_config)
}

impl Guest for CMake {
    fn activate() -> Vec<Command> {
        let c = |id: &str, title: &str| Command {
            id: id.into(),
            title: title.into(),
        };
        vec![
            c("configure", "CMake: Configure"),
            c("build", "CMake: Build"),
            c("run", "CMake: Build and Run"),
            c("test", "CMake: Run Tests (ctest)"),
            c("clean", "CMake: Clean"),
        ]
    }

    fn run_command(id: String) -> Result<(), String> {
        let lists = host::read_file("CMakeLists.txt")
            .map_err(|_| "There is no CMakeLists.txt in the open folder.")?;
        let o = options();
        match id.as_str() {
            "configure" => integrations::open_terminal("cmake configure", "cmake", &configure(&o)),
            "build" => integrations::open_terminal("cmake build", "cmake", &build(&o)),
            "test" => integrations::open_terminal("ctest", "ctest", &test(&o)),
            "clean" => integrations::open_terminal("cmake clean", "cmake", &clean(&o)),
            "run" => {
                let targets = executables(&lists);
                let target = match targets.as_slice() {
                    [one] => one.clone(),
                    [] => return Err("CMakeLists.txt has no add_executable target to run.".into()),
                    many => {
                        return Err(format!(
                            "CMakeLists.txt has several executables ({}); run one from the terminal.",
                            many.join(", ")
                        ));
                    }
                };
                let (program, a) = build_and_run(&o, &target, &integrations::platform());
                integrations::open_terminal(&format!("Run {target}"), &program, &a)
            }
            other => Err(format!("unknown command {other}")),
        }
    }

    fn active_file_changed(_path: Option<String>) {
        let status = if host::read_file("CMakeLists.txt").is_ok() {
            format!("CMake: {}", options().build_type)
        } else {
            String::new()
        };
        host::set_status(&status);
    }
}

export!(CMake);

#[cfg(test)]
mod tests {
    use super::*;

    fn o() -> Options {
        Options::from(|k| match k {
            "build_type" => Some("Release".into()),
            "build_dir" => Some("out/".into()),
            _ => None,
        })
    }

    #[test]
    fn commands_use_the_settings() {
        assert_eq!(
            configure(&o()),
            ["-S", ".", "-B", "out", "-DCMAKE_BUILD_TYPE=Release"]
        );
        let ninja = Options {
            generator: "Ninja".into(),
            ..o()
        };
        assert_eq!(configure(&ninja)[5..], ["-G", "Ninja"]);
        assert_eq!(build(&o()), ["--build", "out", "--config", "Release"]);
        assert_eq!(
            test(&o()),
            ["--test-dir", "out", "-C", "Release", "--output-on-failure"]
        );
        assert_eq!(clean(&o())[4..], ["--target", "clean"]);
        assert_eq!(
            Options::from(|_| None),
            Options {
                build_dir: "build".into(),
                build_type: "Debug".into(),
                generator: String::new()
            }
        );
    }

    #[test]
    fn finds_executable_targets() {
        let lists = "project(demo CXX)\nadd_executable(app src/main.cpp)\nADD_EXECUTABLE( tool\n  tool.cpp )\nadd_executable(Foo::bar ALIAS app)\nadd_executable(imp IMPORTED)\nadd_library(core core.cpp)\n";
        assert_eq!(executables(lists), ["app", "tool"]);
    }

    #[test]
    fn build_and_run_looks_in_both_layouts() {
        let (p, a) = build_and_run(&o(), "app", "windows");
        assert_eq!(p, "powershell");
        assert!(
            a[2].contains("'out/Release/app.exe', 'out/app.exe'"),
            "{}",
            a[2]
        );
        let (p, a) = build_and_run(&o(), "app", "linux");
        assert_eq!(p, "sh");
        assert!(
            a[1].starts_with(
                "cmake --build 'out' --config Release && for exe in 'out/Release/app' 'out/app'"
            ),
            "{}",
            a[1]
        );
    }
}
