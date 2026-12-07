//! Python for Ember Code.
//!
//! Finds the project's virtual environment (or uses the interpreter set in
//! Settings → Plugins → Python), shows it in the status bar for Python files,
//! and adds commands to run the current file, start a REPL, run pytest,
//! create a virtual environment and install requirements, each in a
//! terminal tab. Code intelligence comes from the Pyright language server
//! Ember Code already uses, debugging from debugpy (Run and Debug).

wit_bindgen::generate!({
    world: "extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::plugin::{Command, Guest};

struct Python;

/// Folders checked for a virtual environment, in order.
const VENV_DIRS: &[&str] = &[".venv", "venv", "env"];

/// The interpreter to use and where it came from.
#[derive(Debug, PartialEq)]
struct Interpreter {
    /// A program name (`python`), or a path relative to the open folder.
    program: String,
    /// What the status bar shows, e.g. ".venv" or "python".
    label: String,
}

/// Whether a virtual environment was made on Windows: its `pyvenv.cfg`
/// `home` is a Windows path such as `C:\Python312`.
fn is_windows_venv(cfg: &str) -> bool {
    cfg.lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.trim() == "home")
        .is_some_and(|(_, v)| {
            let v = v.trim();
            v.contains('\\') || v.as_bytes().get(1) == Some(&b':')
        })
}

/// The interpreter of a virtual environment folder, given its `pyvenv.cfg`.
fn venv_interpreter(dir: &str, cfg: &str) -> Interpreter {
    let program = if is_windows_venv(cfg) {
        format!("{dir}/Scripts/python.exe")
    } else {
        format!("{dir}/bin/python")
    };
    Interpreter {
        program,
        label: dir.to_string(),
    }
}

/// The configured interpreter, else the first virtual environment found,
/// else `python` from PATH.
fn interpreter(read: impl Fn(&str) -> Option<String>, configured: Option<String>) -> Interpreter {
    if let Some(program) = configured
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
    {
        let label = program
            .rsplit(['/', '\\'])
            .nth(2)
            .unwrap_or(&program)
            .to_string();
        return Interpreter { program, label };
    }
    for dir in VENV_DIRS {
        if let Some(cfg) = read(&format!("{dir}/pyvenv.cfg")) {
            return Interpreter {
                program: venv_interpreter(dir, &cfg).program,
                label: dir.to_string(),
            };
        }
    }
    Interpreter {
        program: "python".into(),
        label: "python".into(),
    }
}

fn current() -> Interpreter {
    interpreter(
        |p| host::read_file(p).ok(),
        integrations::get_config("interpreter"),
    )
}

fn run(title: &str, args: &[&str]) -> Result<(), String> {
    let python = current();
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    integrations::open_terminal(title, &python.program, &args)
}

fn is_python(path: &str) -> bool {
    [".py", ".pyw", ".pyi"]
        .iter()
        .any(|e| path.to_lowercase().ends_with(e))
}

impl Guest for Python {
    fn activate() -> Vec<Command> {
        let command = |id: &str, title: &str| Command {
            id: id.into(),
            title: title.into(),
        };
        vec![
            command("run-file", "Run Python File in Terminal"),
            command("repl", "Start REPL"),
            command("pytest", "Run Tests (pytest)"),
            command("create-venv", "Create Virtual Environment (.venv)"),
            command(
                "install-requirements",
                "Install Requirements (requirements.txt)",
            ),
            command("show-interpreter", "Show Interpreter"),
        ]
    }

    fn run_command(id: String) -> Result<(), String> {
        match id.as_str() {
            "run-file" => {
                let Some(file) = host::active_file().filter(|f| is_python(f)) else {
                    host::notify("Open a Python file first.", false);
                    return Ok(());
                };
                run("Python", &[&file])
            }
            "repl" => run("Python REPL", &[]),
            "pytest" => run("pytest", &["-m", "pytest"]),
            "create-venv" => {
                // The interpreter on PATH makes the environment; later commands pick it up.
                let base = integrations::get_config("interpreter")
                    .map(|c| c.trim().to_string())
                    .filter(|c| !c.is_empty())
                    .unwrap_or_else(|| "python".into());
                let args = ["-m", "venv", ".venv"].map(String::from).to_vec();
                integrations::open_terminal("Create .venv", &base, &args)
            }
            "install-requirements" => {
                if host::read_file("requirements.txt").is_err() {
                    host::notify("There's no requirements.txt in the open folder.", false);
                    return Ok(());
                }
                run(
                    "pip install",
                    &["-m", "pip", "install", "-r", "requirements.txt"],
                )
            }
            "show-interpreter" => {
                let python = current();
                host::notify(
                    &format!("Python: {} ({})", python.program, python.label),
                    false,
                );
                Ok(())
            }
            other => Err(format!("unknown command {other}")),
        }
    }

    fn active_file_changed(path: Option<String>) {
        let status = match path {
            Some(p) if is_python(&p) => format!("Python: {}", current().label),
            _ => String::new(),
        };
        host::set_status(&status);
    }
}

export!(Python);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_virtual_environment() {
        let windows = "home = C:\\Users\\me\\Python312\nversion = 3.12.1\n";
        let unix = "home = /usr/bin\nversion = 3.12.1\n";
        let read_from = |files: Vec<(&'static str, &'static str)>| {
            move |p: &str| {
                files
                    .iter()
                    .find(|(n, _)| *n == p)
                    .map(|(_, c)| c.to_string())
            }
        };
        assert_eq!(
            interpreter(read_from(vec![("venv/pyvenv.cfg", unix)]), None),
            Interpreter {
                program: "venv/bin/python".into(),
                label: "venv".into()
            }
        );
        assert_eq!(
            interpreter(
                read_from(vec![
                    (".venv/pyvenv.cfg", windows),
                    ("venv/pyvenv.cfg", unix)
                ]),
                None
            ),
            Interpreter {
                program: ".venv/Scripts/python.exe".into(),
                label: ".venv".into()
            },
            ".venv first"
        );
        assert_eq!(
            interpreter(read_from(vec![]), None),
            Interpreter {
                program: "python".into(),
                label: "python".into()
            }
        );
        assert_eq!(
            interpreter(
                read_from(vec![(".venv/pyvenv.cfg", unix)]),
                Some("/opt/py/bin/python3".into())
            ),
            Interpreter {
                program: "/opt/py/bin/python3".into(),
                label: "py".into()
            },
            "the setting wins"
        );
    }

    #[test]
    fn recognises_python_files() {
        assert!(is_python("src/app.py"));
        assert!(is_python("Stubs.PYI"));
        assert!(!is_python("notes.txt"));
    }
}
