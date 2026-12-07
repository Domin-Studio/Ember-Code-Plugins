//! Rust & Cargo for Ember Code.
//!
//! In `Cargo.toml`, hovering a dependency shows the version `Cargo.lock`
//! resolved it to next to the requirement, where it comes from and a docs.rs
//! link. Commands run cargo in a terminal. Code intelligence comes from
//! rust-analyzer, which Ember Code already uses.

wit_bindgen::generate!({
    world: "language-extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::language::{Guest as Language, Location};
use exports::ember::plugin::plugin::{Command, Guest};

struct RustCargo;

/// A dependency named in `Cargo.toml`.
#[derive(Debug, PartialEq)]
struct Dependency {
    /// The name used in code (the key).
    key: String,
    /// The crate's real name (`package = "…"` when renamed).
    package: String,
    /// What is asked for: a version requirement, or where it comes from.
    wanted: String,
}

fn is_dependency_table(header: &str) -> bool {
    let h = header
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim();
    h.ends_with("dependencies")
        || h.starts_with("dependencies.")
        || h.starts_with("dev-dependencies.")
        || h.starts_with("build-dependencies.")
        || h.contains(".dependencies.")
}

/// The value of `key = "…"` inside an inline table such as `{ version = "1", features = [] }`.
fn inline_string(table: &str, key: &str) -> Option<String> {
    let mut rest = table;
    while let Some(i) = rest.find(key) {
        let before_ok = rest[..i]
            .chars()
            .last()
            .is_none_or(|c| c == '{' || c == ',' || c.is_whitespace());
        let after = rest[i + key.len()..].trim_start();
        if before_ok && let Some(v) = after.strip_prefix('=') {
            let v = v.trim_start();
            if let Some(v) = v.strip_prefix('"') {
                return v.split('"').next().map(str::to_string);
            }
            return Some(v.split([',', '}']).next().unwrap_or("").trim().to_string());
        }
        rest = &rest[i + key.len()..];
    }
    None
}

/// What an inline table or string asks for.
fn wanted_of(value: &str) -> String {
    let v = value.trim();
    if let Some(s) = v.strip_prefix('"') {
        return s.split('"').next().unwrap_or("").to_string();
    }
    if let Some(version) = inline_string(v, "version") {
        return version;
    }
    for (key, label) in [("path", "path"), ("git", "git")] {
        if let Some(where_) = inline_string(v, key) {
            return format!("{label} {where_}");
        }
    }
    if inline_string(v, "workspace").as_deref() == Some("true") {
        return "the workspace's version".into();
    }
    v.to_string()
}

/// The dependency on `line` of a `Cargo.toml`.
fn dependency_at(text: &str, line: usize) -> Option<Dependency> {
    let lines: Vec<&str> = text.lines().collect();
    let current = lines.get(line)?.trim();
    let header = lines[..=line]
        .iter()
        .rev()
        .find(|l| l.trim_start().starts_with('['))?
        .trim();
    // `[dependencies.serde]` tables: the name is in the header.
    let h = header.trim_start_matches('[').trim_end_matches(']').trim();
    if let Some((table, name)) = h.rsplit_once('.')
        && table.ends_with("dependencies")
    {
        let name = name.trim_matches('"').to_string();
        let body: Vec<&str> = lines[lines.iter().position(|l| l.trim() == header)? + 1..]
            .iter()
            .take_while(|l| !l.trim_start().starts_with('['))
            .copied()
            .collect();
        let joined = format!("{{ {} }}", body.join(", "));
        let package = inline_string(&joined, "package").unwrap_or_else(|| name.clone());
        return Some(Dependency {
            key: name,
            package,
            wanted: wanted_of(&joined),
        });
    }
    if !is_dependency_table(header) || current.starts_with('#') || current.starts_with('[') {
        return None;
    }
    let (key, value) = current.split_once('=')?;
    let key = key.trim().trim_matches('"').to_string();
    if key.is_empty() {
        return None;
    }
    // Dotted keys: `serde.workspace = true`, `serde.version = "1"`.
    if let Some((name, field)) = key.split_once('.') {
        let name = name.trim().trim_matches('"').to_string();
        let wanted = match field.trim() {
            "workspace" => "the workspace's version".to_string(),
            "path" | "git" => format!("{} {}", field.trim(), wanted_of(value)),
            _ => wanted_of(value),
        };
        return Some(Dependency {
            key: name.clone(),
            package: name,
            wanted,
        });
    }
    let package = inline_string(value, "package").unwrap_or_else(|| key.clone());
    Some(Dependency {
        key,
        package,
        wanted: wanted_of(value),
    })
}

/// Every (version, source) `Cargo.lock` has for `name`.
fn locked(lock: &str, name: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for block in lock.split("[[package]]").skip(1) {
        let field = |k: &str| {
            block.lines().find_map(|l| {
                let (key, v) = l.split_once('=')?;
                (key.trim() == k).then(|| v.trim().trim_matches('"').to_string())
            })
        };
        if field("name").as_deref() == Some(name)
            && let Some(version) = field("version")
        {
            let source = match field("source") {
                Some(s) if s.contains("crates.io-index") => "crates.io".to_string(),
                Some(s) if s.starts_with("git+") => s
                    .trim_start_matches("git+")
                    .split(['?', '#'])
                    .next()
                    .unwrap_or("")
                    .to_string(),
                Some(s) => s,
                None => "a local path".to_string(),
            };
            out.push((version, source));
        }
    }
    out
}

fn hover_text(dep: &Dependency, lock: Option<&str>) -> String {
    let title = if dep.key == dep.package {
        dep.key.clone()
    } else {
        format!("{} (crate {})", dep.key, dep.package)
    };
    let versions = lock.map(|l| locked(l, &dep.package)).unwrap_or_default();
    match versions.as_slice() {
        [] if lock.is_none() => format!(
            "{title}: wants {}. There is no Cargo.lock yet: run cargo build.",
            dep.wanted
        ),
        [] => format!(
            "{title}: wants {}. It isn't in Cargo.lock: run cargo build or cargo update.",
            dep.wanted
        ),
        [(version, source)] => {
            let mut text = format!(
                "{title} {version} locked (wants {})\n\nFrom {source}",
                dep.wanted
            );
            if source == "crates.io" {
                text.push_str(&format!("\n\nhttps://docs.rs/{}/{version}", dep.package));
            }
            text
        }
        many => {
            let list: Vec<String> = many.iter().map(|(v, s)| format!("{v} ({s})")).collect();
            format!(
                "{title}: wants {}. Cargo.lock has {}: {}",
                dep.wanted,
                many.len(),
                list.join(", ")
            )
        }
    }
}

/// The `Cargo.lock` that applies to a `Cargo.toml`: next to it, else in a parent folder.
fn find_lock(manifest: &str) -> Option<String> {
    let mut dir = manifest.rsplit_once('/').map_or("", |(d, _)| d).to_string();
    loop {
        let candidate = if dir.is_empty() {
            "Cargo.lock".to_string()
        } else {
            format!("{dir}/Cargo.lock")
        };
        if let Ok(text) = host::read_file(&candidate) {
            return Some(text);
        }
        if dir.is_empty() {
            return None;
        }
        dir = dir.rsplit_once('/').map_or("", |(d, _)| d).to_string();
    }
}

fn is_cargo_toml(path: &str) -> bool {
    path == "Cargo.toml" || path.ends_with("/Cargo.toml")
}

fn cargo(title: &str, args: &[&str]) -> Result<(), String> {
    integrations::open_terminal(
        title,
        "cargo",
        &args.iter().map(|a| a.to_string()).collect::<Vec<_>>(),
    )
}

impl Guest for RustCargo {
    fn activate() -> Vec<Command> {
        let c = |id: &str, title: &str| Command {
            id: id.into(),
            title: title.into(),
        };
        vec![
            c("check", "Cargo: Check"),
            c("build", "Cargo: Build"),
            c("run", "Cargo: Run"),
            c("test", "Cargo: Test"),
            c("clippy", "Cargo: Clippy"),
            c("fmt", "Cargo: Format (cargo fmt)"),
            c("doc", "Cargo: Open Documentation"),
            c("update", "Cargo: Update Dependencies"),
            c("release", "Cargo: Build Release"),
        ]
    }

    fn run_command(id: String) -> Result<(), String> {
        if host::read_file("Cargo.toml").is_err() {
            return Err("There is no Cargo.toml in the open folder.".into());
        }
        match id.as_str() {
            "check" => cargo("cargo check", &["check"]),
            "build" => cargo("cargo build", &["build"]),
            "run" => cargo("cargo run", &["run"]),
            "test" => cargo("cargo test", &["test"]),
            "clippy" => cargo("cargo clippy", &["clippy", "--all-targets"]),
            "fmt" => cargo("cargo fmt", &["fmt"]),
            "doc" => cargo("cargo doc", &["doc", "--open"]),
            "update" => cargo("cargo update", &["update"]),
            "release" => cargo("cargo build --release", &["build", "--release"]),
            other => Err(format!("unknown command {other}")),
        }
    }

    fn active_file_changed(_path: Option<String>) {}
}

impl Language for RustCargo {
    fn languages() -> Vec<String> {
        vec!["toml".into()]
    }

    fn hover(path: String, text: String, line: u32, _column: u32) -> Option<String> {
        if !is_cargo_toml(&path) {
            return None;
        }
        let dep = dependency_at(&text, line as usize)?;
        Some(hover_text(&dep, find_lock(&path).as_deref()))
    }

    fn definition(_path: String, _text: String, _line: u32, _column: u32) -> Vec<Location> {
        Vec::new()
    }
}

export!(RustCargo);

#[cfg(test)]
mod tests {
    use super::*;

    const TOML: &str = r#"[package]
name = "demo"
version = "0.1.0"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
anyhow = "1"
rand_old = { package = "rand", version = "0.7" }
local = { path = "../local" }
# comment = "1"

[dependencies.tokio]
version = "1.40"
features = ["full"]

[dev-dependencies]
tempfile = { workspace = true }

[target.'cfg(windows)'.dependencies]
winapi = "0.3"
"#;

    const LOCK: &str = r#"version = 4

[[package]]
name = "anyhow"
version = "1.0.98"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "rand"
version = "0.7.3"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "rand"
version = "0.8.5"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "local"
version = "0.2.0"
"#;

    fn dep(line: usize) -> Option<Dependency> {
        dependency_at(TOML, line)
    }

    #[test]
    fn finds_dependencies_in_every_form() {
        let d = dep(5).unwrap();
        assert_eq!((d.key.as_str(), d.wanted.as_str()), ("serde", "1.0"));
        assert_eq!(dep(6).unwrap().wanted, "1");
        let renamed = dep(7).unwrap();
        assert_eq!(
            (
                renamed.key.as_str(),
                renamed.package.as_str(),
                renamed.wanted.as_str()
            ),
            ("rand_old", "rand", "0.7")
        );
        assert_eq!(dep(8).unwrap().wanted, "path ../local");
        assert_eq!(dep(9), None, "comments");
        let tokio = dep(12).unwrap();
        assert_eq!(
            (tokio.key.as_str(), tokio.wanted.as_str()),
            ("tokio", "1.40")
        );
        assert_eq!(dep(16).unwrap().wanted, "the workspace's version");
        assert_eq!(dep(19).unwrap().key, "winapi");
        assert_eq!(dep(1), None, "[package] fields");
        let dotted = "[dependencies]\ngpui.workspace = true\nropey.version = \"1.6\"\n";
        let gpui = dependency_at(dotted, 1).unwrap();
        assert_eq!(
            (gpui.key.as_str(), gpui.wanted.as_str()),
            ("gpui", "the workspace's version")
        );
        assert_eq!(dependency_at(dotted, 2).unwrap().wanted, "1.6");
    }

    #[test]
    fn hover_shows_the_locked_version() {
        assert_eq!(
            hover_text(&dep(6).unwrap(), Some(LOCK)),
            "anyhow 1.0.98 locked (wants 1)\n\nFrom crates.io\n\nhttps://docs.rs/anyhow/1.0.98"
        );
        assert_eq!(
            hover_text(&dep(7).unwrap(), Some(LOCK)),
            "rand_old (crate rand): wants 0.7. Cargo.lock has 2: 0.7.3 (crates.io), 0.8.5 (crates.io)"
        );
        assert_eq!(
            hover_text(&dep(8).unwrap(), Some(LOCK)),
            "local 0.2.0 locked (wants path ../local)\n\nFrom a local path"
        );
        assert!(hover_text(&dep(5).unwrap(), Some(LOCK)).contains("isn't in Cargo.lock"));
        assert!(hover_text(&dep(5).unwrap(), None).contains("no Cargo.lock"));
    }
}
