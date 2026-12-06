//! Claude Code for Ember Code.
//!
//! Adds *Claude Code: Open Claude Code*, which runs Anthropic's Claude Code
//! (the `claude` program the user installed) in an Ember Code terminal tab in
//! the open folder. Signing in with a Claude account happens inside Claude
//! Code itself, so neither this plugin nor Ember Code ever sees credentials.

wit_bindgen::generate!({
    world: "extension",
    path: "wit",
});

use ember::plugin::integrations;
use exports::ember::plugin::plugin::{Command, Guest};

struct ClaudeCode;

impl Guest for ClaudeCode {
    fn activate() -> Vec<Command> {
        vec![Command {
            id: "open".into(),
            title: "Open Claude Code".into(),
        }]
    }

    fn run_command(id: String) -> Result<(), String> {
        if id != "open" {
            return Err(format!("unknown command {id}"));
        }
        // An optional `program` setting points at a claude that isn't on PATH.
        let program = integrations::get_config("program")
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| "claude".to_string());
        // If it isn't installed, Ember Code says so instead of opening a tab.
        integrations::open_terminal("Claude Code", &program, &[])
    }

    fn active_file_changed(_path: Option<String>) {}
}

export!(ClaudeCode);
