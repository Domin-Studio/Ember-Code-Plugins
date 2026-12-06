//! Discord Rich Presence for Ember Code.
//!
//! Shows "Editing" (or "Idle") in the user's Discord profile through the
//! Discord app on their computer. The plugin never opens the socket itself:
//! it asks the host (`ipc:discord`), which only talks to the local app. The
//! file and folder names are shown only when the user turns them on.

wit_bindgen::generate!({
    world: "extension",
    path: "wit",
});

use ember::plugin::{host, integrations};
use exports::ember::plugin::plugin::{Command, Guest};

struct DiscordPresence;

/// The plugin's settings, from `[plugins."ember.discord-presence"]`.
struct Config {
    client_id: String,
    show_file_name: bool,
    show_project: bool,
}

impl Config {
    fn read() -> Self {
        let flag = |key: &str| integrations::get_config(key).is_some_and(|v| v.trim() == "true");
        Self {
            client_id: integrations::get_config("client_id")
                .unwrap_or_default()
                .trim()
                .to_string(),
            show_file_name: flag("show_file_name"),
            show_project: flag("show_project"),
        }
    }
}

/// What Discord shows: only the names the settings allow.
fn activity(config: &Config, file: Option<&str>, project: Option<&str>) -> (String, String) {
    let details = match file {
        Some(path) if config.show_file_name => {
            let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
            format!("Editing {name}")
        }
        Some(_) => "Editing".to_string(),
        None => "Idle".to_string(),
    };
    let state = match project {
        Some(name) if config.show_project => format!("in {name}"),
        _ => String::new(),
    };
    (details, state)
}

fn update(file: Option<&str>) {
    let config = Config::read();
    if config.client_id.is_empty() {
        return;
    }
    let project = integrations::workspace_name();
    let (details, state) = activity(&config, file, project.as_deref());
    if let Err(e) = integrations::discord_set_activity(&config.client_id, &details, &state) {
        host::log(&format!("discord-presence: {e}"));
    }
}

impl Guest for DiscordPresence {
    fn activate() -> Vec<Command> {
        if Config::read().client_id.is_empty() {
            host::notify(
                "Discord Presence needs a Discord application ID: set client_id under \
                 [plugins.\"ember.discord-presence\"] in settings.toml, then restart Ember Code.",
                false,
            );
        } else {
            update(host::active_file().as_deref());
        }
        Vec::new()
    }

    fn run_command(id: String) -> Result<(), String> {
        Err(format!("unknown command {id}"))
    }

    fn active_file_changed(path: Option<String>) {
        update(path.as_deref());
    }
}

export!(DiscordPresence);

#[cfg(test)]
mod tests {
    use super::*;

    fn config(show_file_name: bool, show_project: bool) -> Config {
        Config {
            client_id: "1".into(),
            show_file_name,
            show_project,
        }
    }

    #[test]
    fn names_stay_private_unless_turned_on() {
        let file = Some("src/secret/plans.rs");
        let project = Some("secret-project");
        assert_eq!(
            activity(&config(false, false), file, project),
            ("Editing".into(), String::new())
        );
        assert_eq!(
            activity(&config(true, true), file, project),
            ("Editing plans.rs".into(), "in secret-project".into())
        );
        assert_eq!(
            activity(&config(true, false), Some("a\\b.txt"), None),
            ("Editing b.txt".into(), String::new())
        );
        assert_eq!(
            activity(&config(true, true), None, None),
            ("Idle".into(), String::new())
        );
    }
}
