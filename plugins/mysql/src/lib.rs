//! MySQL for Ember Code.
//!
//! Open a `mysql` shell, run the current `.sql` file and dump a database,
//! each in a terminal tab with the connection from Settings → Plugins →
//! MySQL. The password is asked for in the terminal (`-p`) and is never
//! stored. Snippets cover common MySQL statements.

wit_bindgen::generate!({
    world: "extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::plugin::{Command, Guest};

struct MySql;

#[derive(Debug, PartialEq)]
struct Connection {
    host: String,
    port: String,
    user: String,
    database: String,
}

/// Values go to the program as separate arguments; still refuse ones that
/// look like options or contain quotes, so a setting can't turn into a flag.
fn plain(name: &str, value: &str) -> Result<String, String> {
    if value.starts_with('-') || value.contains(['"', '\'', '`', ';', '\n']) {
        return Err(format!(
            "The MySQL {name} \"{value}\" contains characters that aren't allowed."
        ));
    }
    Ok(value.to_string())
}

impl Connection {
    fn from(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let get = |k: &str, default: &str| {
            get(k)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| default.into())
        };
        let port = get("port", "3306");
        if !port.parse::<u16>().is_ok_and(|p| p > 0) {
            return Err(format!(
                "The MySQL port \"{port}\" isn't a port number (1-65535)."
            ));
        }
        Ok(Connection {
            host: plain("host", &get("host", "localhost"))?,
            port,
            user: plain("user", &get("user", "root"))?,
            database: plain("database", &get("database", ""))?,
        })
    }

    /// `-h host -P port -u user -p`: the password is asked for in the terminal.
    fn args(&self) -> Vec<String> {
        vec![
            "-h".into(),
            self.host.clone(),
            "-P".into(),
            self.port.clone(),
            "-u".into(),
            self.user.clone(),
            "-p".into(),
        ]
    }
}

fn shell_args(c: &Connection) -> Vec<String> {
    let mut a = c.args();
    if !c.database.is_empty() {
        a.push(c.database.clone());
    }
    a
}

/// Runs `file` with the client's `source` command (paths with spaces are fine).
fn run_file_args(c: &Connection, file: &str) -> Result<Vec<String>, String> {
    if file.contains(['"', ';', '\n']) {
        return Err("The file's path contains characters the mysql client can't source.".into());
    }
    let mut a = shell_args(c);
    a.push("-e".into());
    a.push(format!("source {file}"));
    a.push("--verbose".into());
    Ok(a)
}

fn dump_args(c: &Connection) -> Result<Vec<String>, String> {
    if c.database.is_empty() {
        return Err("Set the database to dump in Settings → Plugins → MySQL.".into());
    }
    let mut a = c.args();
    a.push(format!("--result-file={}-dump.sql", c.database));
    a.push(c.database.clone());
    Ok(a)
}

impl Guest for MySql {
    fn activate() -> Vec<Command> {
        let c = |id: &str, title: &str| Command {
            id: id.into(),
            title: title.into(),
        };
        vec![
            c("shell", "MySQL: Open Shell"),
            c("run", "MySQL: Run Current SQL File"),
            c("dump", "MySQL: Dump Database to File"),
        ]
    }

    fn run_command(id: String) -> Result<(), String> {
        let c = Connection::from(integrations::get_config)?;
        match id.as_str() {
            "shell" => {
                integrations::open_terminal(&format!("mysql {}", c.host), "mysql", &shell_args(&c))
            }
            "run" => {
                let file = host::active_file().ok_or(
                    "Open a .sql file in the folder first (save it to run the latest text).",
                )?;
                if !file.to_ascii_lowercase().ends_with(".sql") {
                    return Err("The active file isn't a .sql file.".into());
                }
                integrations::open_terminal("mysql source", "mysql", &run_file_args(&c, &file)?)
            }
            "dump" => integrations::open_terminal("mysqldump", "mysqldump", &dump_args(&c)?),
            other => Err(format!("unknown command {other}")),
        }
    }

    fn active_file_changed(_path: Option<String>) {}
}

export!(MySql);

#[cfg(test)]
mod tests {
    use super::*;

    fn conn(db: &str) -> Connection {
        Connection::from(|k| (k == "database").then(|| db.to_string())).unwrap()
    }

    #[test]
    fn connection_arguments() {
        assert_eq!(
            shell_args(&conn("")),
            ["-h", "localhost", "-P", "3306", "-u", "root", "-p"]
        );
        assert_eq!(shell_args(&conn("shop")).last().unwrap(), "shop");
        let run = run_file_args(&conn("shop"), "db/schema v2.sql").unwrap();
        assert_eq!(
            run[7..],
            ["shop", "-e", "source db/schema v2.sql", "--verbose"]
        );
        assert_eq!(
            dump_args(&conn("shop")).unwrap()[7..],
            ["--result-file=shop-dump.sql", "shop"]
        );
        assert!(dump_args(&conn("")).is_err());
    }

    #[test]
    fn settings_cannot_become_options() {
        assert!(Connection::from(|k| (k == "host").then(|| "--init-command=x".into())).is_err());
        assert!(Connection::from(|k| (k == "user").then(|| "root'; drop".into())).is_err());
        assert!(Connection::from(|k| (k == "port").then(|| "33a".into())).is_err());
        assert!(run_file_args(&conn(""), "a\";b.sql").is_err());
    }
}
