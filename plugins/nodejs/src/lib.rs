//! Node.js & npm for Ember Code.
//!
//! In `package.json`, hovering a dependency shows the version installed in
//! `node_modules` next to the range asked for, with the package's description
//! and licence; Go to Definition (F12) opens that package's `package.json`.
//! Commands run npm in a terminal, and snippets cover common Node code.

wit_bindgen::generate!({
    world: "language-extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::language::{Guest as Language, Location};
use exports::ember::plugin::plugin::{Command, Guest};

struct NodeJs;

const DEPENDENCY_SECTIONS: &[&str] = &[
    "dependencies",
    "devDependencies",
    "peerDependencies",
    "optionalDependencies",
    "bundleDependencies",
];

/// A dependency named on a `package.json` line: its name and the range asked for.
#[derive(Debug, PartialEq)]
struct Dependency {
    name: String,
    wanted: String,
}

/// The JSON string tokens of `text`: (start, end) char offsets including the quotes.
fn strings(chars: &[char]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '"' {
            let start = i;
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            out.push((start, i.min(chars.len() - 1)));
        }
        i += 1;
    }
    out
}

/// The char offset of (`line`, `column`).
fn offset(text: &str, line: usize, column: usize) -> Option<usize> {
    let mut at = 0;
    for (n, l) in text.split('\n').enumerate() {
        if n == line {
            return (column <= l.chars().count()).then_some(at + column);
        }
        at += l.chars().count() + 1;
    }
    None
}

/// The dependency at (`line`, `column`) of a `package.json`, formatted or on one line.
fn dependency_at(text: &str, line: usize, column: usize) -> Option<Dependency> {
    let chars: Vec<char> = text.chars().collect();
    let pos = offset(text, line, column)?;
    let tokens = strings(&chars);
    let text_of = |(a, b): (usize, usize)| chars[a + 1..b].iter().collect::<String>();
    let is_key =
        |(_, b): (usize, usize)| chars[b + 1..].iter().find(|c| !c.is_whitespace()) == Some(&':');
    // The key the cursor is on, or the key of the value it is on.
    let ix = tokens.iter().position(|&(a, b)| a <= pos && pos <= b)?;
    let key_ix = if is_key(tokens[ix]) {
        ix
    } else {
        ix.checked_sub(1).filter(|&k| is_key(tokens[k]))?
    };
    let value = *tokens.get(key_ix + 1)?;
    // The value must be the string right after the colon.
    let between: String = chars[tokens[key_ix].1 + 1..value.0].iter().collect();
    if between.trim() != ":" {
        return None;
    }
    // The object the pair is in: walk back to its unmatched `{`, outside strings.
    let in_string = |i: usize| tokens.iter().any(|&(a, b)| a <= i && i <= b);
    let mut depth = 0;
    let mut open = None;
    for i in (0..tokens[key_ix].0).rev() {
        if in_string(i) {
            continue;
        }
        match chars[i] {
            '}' => depth += 1,
            '{' if depth == 0 => {
                open = Some(i);
                break;
            }
            '{' => depth -= 1,
            _ => {}
        }
    }
    let open = open?;
    let section = tokens
        .iter()
        .rev()
        .find(|&&(_, b)| b < open && is_key((0, b)))?;
    let section = text_of(*section);
    DEPENDENCY_SECTIONS
        .contains(&section.as_str())
        .then(|| Dependency {
            name: text_of(tokens[key_ix]),
            wanted: text_of(value),
        })
}

/// A top-level string field of a `package.json` (the first `"key": "…"`).
fn string_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let at = json.find(&needle)? + needle.len();
    let rest = json[at..]
        .trim_start()
        .strip_prefix(':')?
        .trim_start()
        .strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.extend(chars.next()),
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}

/// The folder of a file path (relative, `/`-separated), with a trailing `/`, or "".
fn folder_of(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..=i])
}

/// Where a package's manifest is, next to the `package.json` that needs it.
fn installed_manifest(package_json: &str, name: &str) -> String {
    format!(
        "{}node_modules/{name}/package.json",
        folder_of(package_json)
    )
}

fn hover_text(dep: &Dependency, installed: Option<&str>) -> String {
    match installed {
        Some(manifest) => {
            let version = string_field(manifest, "version").unwrap_or_else(|| "?".into());
            let mut text = format!("{} {version} installed (wants {})", dep.name, dep.wanted);
            if let Some(d) = string_field(manifest, "description").filter(|d| !d.is_empty()) {
                text.push_str(&format!("\n\n{d}"));
            }
            let licence = string_field(manifest, "license");
            let home = string_field(manifest, "homepage");
            match (licence, home) {
                (Some(l), Some(h)) => text.push_str(&format!("\n\nLicence: {l} · {h}")),
                (Some(l), None) => text.push_str(&format!("\n\nLicence: {l}")),
                (None, Some(h)) => text.push_str(&format!("\n\n{h}")),
                (None, None) => {}
            }
            text
        }
        None => format!(
            "{} {} is not installed. Run npm install (npm: Install Dependencies).",
            dep.name, dep.wanted
        ),
    }
}

fn is_package_json(path: &str) -> bool {
    path == "package.json" || path.ends_with("/package.json")
}

fn npm(title: &str, args: &[&str]) -> Result<(), String> {
    integrations::open_terminal(
        title,
        "npm",
        &args.iter().map(|a| a.to_string()).collect::<Vec<_>>(),
    )
}

impl Guest for NodeJs {
    fn activate() -> Vec<Command> {
        let c = |id: &str, title: &str| Command {
            id: id.into(),
            title: title.into(),
        };
        vec![
            c("install", "npm: Install Dependencies"),
            c("ci", "npm: Clean Install (npm ci)"),
            c("outdated", "npm: Show Outdated Packages"),
            c("audit", "npm: Audit Dependencies"),
            c("update", "npm: Update Packages"),
        ]
    }

    fn run_command(id: String) -> Result<(), String> {
        if host::read_file("package.json").is_err() {
            return Err("There is no package.json in the open folder.".into());
        }
        match id.as_str() {
            "install" => npm("npm install", &["install"]),
            "ci" => npm("npm ci", &["ci"]),
            "outdated" => npm("npm outdated", &["outdated"]),
            "audit" => npm("npm audit", &["audit"]),
            "update" => npm("npm update", &["update"]),
            other => Err(format!("unknown command {other}")),
        }
    }

    fn active_file_changed(_path: Option<String>) {}
}

impl Language for NodeJs {
    fn languages() -> Vec<String> {
        vec!["json".into()]
    }

    fn hover(path: String, text: String, line: u32, column: u32) -> Option<String> {
        if !is_package_json(&path) {
            return None;
        }
        let dep = dependency_at(&text, line as usize, column as usize)?;
        let manifest = host::read_file(&installed_manifest(&path, &dep.name)).ok();
        Some(hover_text(&dep, manifest.as_deref()))
    }

    fn definition(path: String, text: String, line: u32, column: u32) -> Vec<Location> {
        if !is_package_json(&path) {
            return Vec::new();
        }
        let Some(dep) = dependency_at(&text, line as usize, column as usize) else {
            return Vec::new();
        };
        let target = installed_manifest(&path, &dep.name);
        if host::read_file(&target).is_err() {
            return Vec::new();
        }
        vec![Location {
            path: target,
            line: 0,
            column: 0,
            end_line: 0,
            end_column: 0,
        }]
    }
}

export!(NodeJs);

#[cfg(test)]
mod tests {
    use super::*;

    const PKG: &str = r#"{
  "name": "demo",
  "version": "1.0.0",
  "scripts": {
    "start": "node index.js"
  },
  "dependencies": {
    "express": "^4.18.2",
    "@scope/tool": "~2.0.0"
  },
  "devDependencies": {
    "eslint": "^9.0.0"
  }
}"#;

    #[test]
    fn finds_dependencies_but_not_other_pairs() {
        assert_eq!(
            dependency_at(PKG, 7, 6),
            Some(Dependency {
                name: "express".into(),
                wanted: "^4.18.2".into()
            })
        );
        assert_eq!(
            dependency_at(PKG, 8, 20).map(|d| d.name),
            Some("@scope/tool".into())
        );
        assert_eq!(
            dependency_at(PKG, 11, 5).map(|d| d.name),
            Some("eslint".into())
        );
        assert_eq!(
            dependency_at(PKG, 4, 6),
            None,
            "scripts aren't dependencies"
        );
        assert_eq!(
            dependency_at(PKG, 1, 4),
            None,
            "top-level fields aren't either"
        );
        assert_eq!(dependency_at(PKG, 7, 0), None, "left of the key");
    }

    #[test]
    fn works_on_one_line_package_json() {
        let one = r#"{"name":"js-demo","devDependencies":{"eslint":"^9.39.5","prettier":"^3.10.2"},"scripts":{"x":"y"}}"#;
        let at = |needle: &str| one.find(needle).unwrap() + 1;
        assert_eq!(
            dependency_at(one, 0, at("prettier")).map(|d| d.wanted),
            Some("^3.10.2".into())
        );
        assert_eq!(
            dependency_at(one, 0, at("^9.39")).map(|d| d.name),
            Some("eslint".into()),
            "on the value too"
        );
        assert_eq!(dependency_at(one, 0, at("\"x\"")), None);
        assert_eq!(dependency_at(one, 0, at("js-demo")), None);
    }

    #[test]
    fn hover_shows_the_installed_version() {
        let dep = Dependency {
            name: "express".into(),
            wanted: "^4.18.2".into(),
        };
        let manifest = r#"{"name":"express","description":"Fast, \"minimal\" web framework","version":"4.21.2","license":"MIT","homepage":"https://expressjs.com/"}"#;
        assert_eq!(
            hover_text(&dep, Some(manifest)),
            "express 4.21.2 installed (wants ^4.18.2)\n\nFast, \"minimal\" web framework\n\nLicence: MIT · https://expressjs.com/"
        );
        assert!(hover_text(&dep, None).contains("not installed"));
    }

    #[test]
    fn packages_are_found_next_to_their_package_json() {
        assert_eq!(
            installed_manifest("package.json", "express"),
            "node_modules/express/package.json"
        );
        assert_eq!(
            installed_manifest("web/package.json", "@a/b"),
            "web/node_modules/@a/b/package.json"
        );
        assert!(is_package_json("web/package.json") && !is_package_json("web/my-package.json"));
    }
}
