//! PHP for Ember Code.
//!
//! Start PHP's built-in development server, check the current file's syntax
//! (`php -l`), run it, and run Composer, each in a terminal tab. Snippets cover
//! common PHP code.

wit_bindgen::generate!({
    world: "extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::plugin::{Command, Guest};

struct Php;

#[derive(Debug, PartialEq)]
struct Options {
    php: String,
    port: String,
    docroot: String,
}

impl Options {
    fn from(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let get = |k: &str, default: &str| {
            get(k)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| default.into())
        };
        let port = get("port", "8000");
        if !port.parse::<u16>().is_ok_and(|p| p > 0) {
            return Err(format!(
                "The PHP server port \"{port}\" isn't a port number (1-65535)."
            ));
        }
        let docroot = get("docroot", ".");
        if docroot.contains("..") || docroot.starts_with(['/', '\\']) || docroot.contains(':') {
            return Err(format!(
                "The document root \"{docroot}\" must be a folder inside the open folder."
            ));
        }
        Ok(Options {
            php: get("php", "php"),
            port,
            docroot,
        })
    }
}

fn serve_args(o: &Options) -> Vec<String> {
    vec![
        "-S".into(),
        format!("localhost:{}", o.port),
        "-t".into(),
        o.docroot.clone(),
    ]
}

fn is_php(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(ext.to_ascii_lowercase().as_str(), "php" | "phtml" | "inc")
    })
}

fn current_php_file() -> Result<String, String> {
    match host::active_file() {
        Some(f) if is_php(&f) => Ok(f),
        Some(_) => Err("The active file isn't a PHP file.".into()),
        None => {
            Err("Open a PHP file in the folder first (save it to check the latest text).".into())
        }
    }
}

impl Guest for Php {
    fn activate() -> Vec<Command> {
        let c = |id: &str, title: &str| Command {
            id: id.into(),
            title: title.into(),
        };
        vec![
            c("serve", "PHP: Start Development Server"),
            c("lint", "PHP: Check Syntax of Current File"),
            c("run", "PHP: Run Current File"),
            c("composer-install", "Composer: Install"),
            c("composer-update", "Composer: Update"),
        ]
    }

    fn run_command(id: String) -> Result<(), String> {
        let o = Options::from(integrations::get_config)?;
        match id.as_str() {
            "serve" => integrations::open_terminal(
                &format!("php -S localhost:{}", o.port),
                &o.php,
                &serve_args(&o),
            ),
            "lint" => {
                let file = current_php_file()?;
                integrations::open_terminal("php -l", &o.php, &["-l".into(), file])
            }
            "run" => {
                let file = current_php_file()?;
                let name = file.rsplit('/').next().unwrap_or(&file).to_string();
                integrations::open_terminal(&format!("php {name}"), &o.php, &[file])
            }
            "composer-install" | "composer-update" => {
                if host::read_file("composer.json").is_err() {
                    return Err("There is no composer.json in the open folder.".into());
                }
                let verb = id.trim_start_matches("composer-");
                integrations::open_terminal(&format!("composer {verb}"), "composer", &[verb.into()])
            }
            other => Err(format!("unknown command {other}")),
        }
    }

    fn active_file_changed(_path: Option<String>) {}
}

export!(Php);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_and_server_arguments() {
        let o = Options::from(|_| None).unwrap();
        assert_eq!(
            o,
            Options {
                php: "php".into(),
                port: "8000".into(),
                docroot: ".".into()
            }
        );
        assert_eq!(serve_args(&o), ["-S", "localhost:8000", "-t", "."]);
        let custom = Options::from(|k| match k {
            "port" => Some("8080".into()),
            "docroot" => Some("public".into()),
            "php" => Some("C:/xampp/php/php.exe".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(
            serve_args(&custom),
            ["-S", "localhost:8080", "-t", "public"]
        );
        assert_eq!(custom.php, "C:/xampp/php/php.exe");
    }

    #[test]
    fn bad_settings_are_refused() {
        assert!(
            Options::from(|k| (k == "port").then(|| "80a".into()))
                .unwrap_err()
                .contains("port")
        );
        assert!(Options::from(|k| (k == "port").then(|| "0".into())).is_err());
        for bad in ["../www", "/var/www", "C:/www"] {
            assert!(
                Options::from(|k| (k == "docroot").then(|| bad.into())).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn recognises_php_files() {
        assert!(is_php("public/index.php") && is_php("views/a.PHTML") && is_php("lib/x.inc"));
        assert!(!is_php("index.html") && !is_php("php"));
    }
}
