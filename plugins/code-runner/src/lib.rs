//! Code Runner for Ember Code.
//!
//! **Run Code** runs the active file in a terminal tab with the usual tool
//! for its language: `python`, `node`, `go run`, `ruby`, … Compiled languages
//! (C, C++, a single Rust file) are built next to the source and then run.
//! A custom command can replace the built-in choice.

wit_bindgen::generate!({
    world: "extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::plugin::{Command, Guest};

struct CodeRunner;

/// How to run a file.
#[derive(Debug, PartialEq)]
enum Plan {
    /// A program with arguments.
    Program(String, Vec<String>),
    /// A command line for the platform's shell (PowerShell on Windows, sh elsewhere).
    Shell(String),
}

fn program(name: &str, args: &[&str]) -> Plan {
    Plan::Program(name.into(), args.iter().map(|a| a.to_string()).collect())
}

/// A path for the shell: single-quoted (both PowerShell and sh), with `./`
/// so a program in the open folder isn't looked up on PATH.
fn quote(path: &str, windows: bool) -> String {
    let path = if path.starts_with('/') || path.starts_with("./") || path.get(1..2) == Some(":") {
        path.to_string()
    } else {
        format!("./{path}")
    };
    if windows {
        format!("'{}'", path.replace('\'', "''"))
    } else {
        format!("'{}'", path.replace('\'', r"'\''"))
    }
}

/// Compile `file` with `compile` (the compiler and its options, output last),
/// then run the result.
fn compile_and_run(compiler: &str, flags: &str, file: &str, stem: &str, windows: bool) -> Plan {
    let out = if windows {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    };
    let (src, exe) = (quote(file, windows), quote(&out, windows));
    let flags = if flags.is_empty() {
        String::new()
    } else {
        format!("{flags} ")
    };
    Plan::Shell(if windows {
        format!("{compiler} {flags}{src} -o {exe}; if ($?) {{ & {exe} }}")
    } else {
        format!("{compiler} {flags}{src} -o {exe} && {exe}")
    })
}

/// Fills `$file`, `$fileNoExt`, `$fileName` and `$dir` in a custom command.
fn expand(template: &str, file: &str) -> String {
    let (dir, name) = file.rsplit_once('/').unwrap_or(("", file));
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    template
        .replace("$fileNoExt", stem)
        .replace("$fileName", name)
        .replace("$file", file)
        .replace("$dir", if dir.is_empty() { "." } else { dir })
}

/// The plan for `file` (relative to the open folder, `/`-separated).
fn plan(file: &str, platform: &str, has_cargo: bool, custom: Option<&str>) -> Result<Plan, String> {
    if let Some(template) = custom.map(str::trim).filter(|c| !c.is_empty()) {
        return Ok(Plan::Shell(expand(template, file)));
    }
    let windows = platform == "windows";
    let name = file.rsplit('/').next().unwrap_or(file);
    let (stem, ext) = match file.rsplit_once('.') {
        Some((stem, ext)) if !ext.contains('/') => (stem, ext.to_ascii_lowercase()),
        _ => {
            return Err(format!(
                "Code Runner doesn't know how to run {name}: it has no extension."
            ));
        }
    };
    let python = if windows { "python" } else { "python3" };
    Ok(match ext.as_str() {
        "py" => program(python, &["-u", file]),
        "js" | "mjs" | "cjs" => program("node", &[file]),
        "ts" | "mts" | "cts" => program("npx", &["--yes", "tsx", file]),
        "go" => program("go", &["run", file]),
        "rb" => program("ruby", &[file]),
        "php" => program("php", &[file]),
        "pl" => program("perl", &[file]),
        "lua" => program("lua", &[file]),
        "r" => program("Rscript", &[file]),
        "jl" => program("julia", &[file]),
        "swift" => program("swift", &[file]),
        "dart" => program("dart", &["run", file]),
        "groovy" => program("groovy", &[file]),
        "hs" => program("runghc", &[file]),
        "exs" | "ex" => program("elixir", &[file]),
        "java" => program("java", &[file]), // single-file source launch (Java 11+)
        "kts" => program("kotlinc", &["-script", file]),
        "fsx" => program("dotnet", &["fsi", file]),
        "sh" => program("bash", &[file]),
        "ps1" if windows => program(
            "powershell",
            &["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", file],
        ),
        "ps1" => program("pwsh", &["-NoProfile", "-File", file]),
        "bat" | "cmd" if windows => program("cmd", &["/c", file]),
        "rs" if has_cargo => program("cargo", &["run"]),
        "rs" => compile_and_run("rustc", "", file, stem, windows),
        "c" => compile_and_run("gcc", "", file, stem, windows),
        "cpp" | "cc" | "cxx" | "c++" => compile_and_run("g++", "-std=c++17", file, stem, windows),
        _ => {
            return Err(format!(
                "Code Runner doesn't know how to run .{ext} files. Set a custom command in Settings → Plugins → Code Runner."
            ));
        }
    })
}

/// The program and arguments to start for a plan.
fn launch(plan: Plan, platform: &str) -> (String, Vec<String>) {
    match plan {
        Plan::Program(p, args) => (p, args),
        Plan::Shell(line) if platform == "windows" => (
            "powershell".into(),
            vec!["-NoProfile".into(), "-Command".into(), line],
        ),
        Plan::Shell(line) => ("sh".into(), vec!["-c".into(), line]),
    }
}

impl Guest for CodeRunner {
    fn activate() -> Vec<Command> {
        vec![Command {
            id: "run".into(),
            title: "Code Runner: Run Code".into(),
        }]
    }

    fn run_command(id: String) -> Result<(), String> {
        if id != "run" {
            return Err(format!("unknown command {id}"));
        }
        let file = host::active_file()
            .ok_or("Open a file in the folder first (save it to run the latest text).")?;
        let platform = integrations::platform();
        let has_cargo = host::read_file("Cargo.toml").is_ok();
        let custom = integrations::get_config("command");
        let plan = plan(&file, &platform, has_cargo, custom.as_deref())?;
        let (program, args) = launch(plan, &platform);
        let name = file.rsplit('/').next().unwrap_or(&file);
        integrations::open_terminal(&format!("Run {name}"), &program, &args)
    }

    fn active_file_changed(_path: Option<String>) {}
}

export!(CodeRunner);

#[cfg(test)]
mod tests {
    use super::*;

    fn p(file: &str, platform: &str) -> Plan {
        plan(file, platform, false, None).unwrap()
    }

    #[test]
    fn interpreters_get_the_file() {
        assert_eq!(
            p("src/app.py", "windows"),
            program("python", &["-u", "src/app.py"])
        );
        assert_eq!(
            p("src/app.py", "linux"),
            program("python3", &["-u", "src/app.py"])
        );
        assert_eq!(p("index.JS", "linux"), program("node", &["index.JS"]));
        assert_eq!(
            p("tool.ts", "macos"),
            program("npx", &["--yes", "tsx", "tool.ts"])
        );
        assert_eq!(p("main.go", "linux"), program("go", &["run", "main.go"]));
        assert_eq!(p("Hello.java", "windows"), program("java", &["Hello.java"]));
        assert_eq!(
            p("x.ps1", "windows"),
            program(
                "powershell",
                &["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "x.ps1"]
            )
        );
        assert_eq!(
            p("x.ps1", "linux"),
            program("pwsh", &["-NoProfile", "-File", "x.ps1"])
        );
    }

    #[test]
    fn compiled_languages_build_then_run() {
        assert_eq!(
            p("src/main.c", "linux"),
            Plan::Shell("gcc './src/main.c' -o './src/main' && './src/main'".into())
        );
        assert_eq!(
            p("hello.cpp", "windows"),
            Plan::Shell(
                "g++ -std=c++17 './hello.cpp' -o './hello.exe'; if ($?) { & './hello.exe' }".into()
            )
        );
        assert_eq!(
            p("it's.c", "linux"),
            Plan::Shell(r"gcc './it'\''s.c' -o './it'\''s' && './it'\''s'".into())
        );
        assert_eq!(
            p("it's.c", "windows"),
            Plan::Shell("gcc './it''s.c' -o './it''s.exe'; if ($?) { & './it''s.exe' }".into())
        );
        // A Cargo project runs with cargo; a lone .rs file is compiled with rustc.
        assert_eq!(
            plan("src/main.rs", "linux", true, None).unwrap(),
            program("cargo", &["run"])
        );
        assert_eq!(
            p("scratch.rs", "linux"),
            Plan::Shell("rustc './scratch.rs' -o './scratch' && './scratch'".into())
        );
    }

    #[test]
    fn shell_plans_launch_the_platform_shell() {
        let (prog, args) = launch(Plan::Shell("echo hi".into()), "windows");
        assert_eq!(
            (prog.as_str(), args),
            (
                "powershell",
                vec![
                    "-NoProfile".to_string(),
                    "-Command".into(),
                    "echo hi".into()
                ]
            )
        );
        let (prog, args) = launch(Plan::Shell("echo hi".into()), "linux");
        assert_eq!(
            (prog.as_str(), args),
            ("sh", vec!["-c".to_string(), "echo hi".into()])
        );
    }

    #[test]
    fn custom_command_wins() {
        assert_eq!(
            plan(
                "src/a.py",
                "linux",
                false,
                Some("pypy3 $file # in $dir as $fileName ($fileNoExt)")
            )
            .unwrap(),
            Plan::Shell("pypy3 src/a.py # in src as a.py (src/a)".into())
        );
        assert_eq!(
            plan("a.py", "linux", false, Some("  ")).unwrap(),
            program("python3", &["-u", "a.py"])
        );
    }

    #[test]
    fn unknown_files_explain_themselves() {
        assert!(
            plan("notes.txt", "linux", false, None)
                .unwrap_err()
                .contains(".txt")
        );
        assert!(
            plan("Makefile", "linux", false, None)
                .unwrap_err()
                .contains("no extension")
        );
        assert!(
            plan("x.bat", "linux", false, None).is_err(),
            "batch files only on Windows"
        );
    }
}
