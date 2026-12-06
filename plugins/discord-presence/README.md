# Discord Presence

Shows in your Discord profile that you're coding in Ember Code: "Editing" (or "Idle") and how long the
session has run.

## Permissions
- **Talk to the Discord app on this computer** (`ipc:discord`): Ember Code passes the presence to the
  Discord app's local socket. Nothing is sent to Discord's servers by Ember Code, and the plugin itself
  never touches the socket.
- **Read files in the open folder** (`workspace.read`): used only to know which file and folder are
  open, so they can be named if you allow it. The plugin doesn't read file contents.

## Setup
Discord needs an application to show a presence for:

1. In the [Discord Developer Portal](https://discord.com/developers/applications) choose **New
   Application**. Its name (e.g. "Ember Code") is what Discord shows.
2. Copy the **Application ID** from *General Information*.
3. In Ember Code run *Preferences: Open Settings File (TOML)* and add:

```toml
[plugins."ember.discord-presence"]
client_id = "123456789012345678"
show_file_name = false   # true: "Editing main.rs" instead of "Editing"
show_project = false     # true: also "in my-project"
```

4. Restart Ember Code. Optional: upload an image with the key `ember-code` under **Rich Presence → Art
   Assets** to show a logo.

Uninstalling the plugin or closing Ember Code clears the presence.

## Build
```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/discord_presence.wasm plugin.wasm
```
or `ember-plugin build && ember-plugin package` with the Ember Code plugin tool. Needs Ember Code with
plugin API 0.2.
