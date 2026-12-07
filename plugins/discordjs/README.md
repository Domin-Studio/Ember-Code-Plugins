# discord.js Snippets

Snippets for [discord.js](https://discord.js.org) v14 bots in JavaScript and TypeScript files. Type a
prefix (or press `Ctrl+Space`), choose the snippet, then Tab through its placeholders.

| Prefix | Inserts |
|---|---|
| `djs-client` / `dclient` | A `Client` with intents, a ready log, and `client.login(process.env.DISCORD_TOKEN)` |
| `djs-on` / `don` | `client.on(Events.…)` with a choice of common events |
| `djs-message` / `dmsg` | A prefix command handler for `MessageCreate` |
| `djs-slash` / `dslash` | A slash command module (`data` + `execute`), named after the file |
| `djs-option` / `dopt` | An option for a `SlashCommandBuilder` (string, user, channel…) |
| `djs-interaction` / `dint` | An `InteractionCreate` router with error replies |
| `djs-deploy` / `ddeploy` | Registering commands with `REST` and `Routes` |
| `djs-embed` / `dembed` | An `EmbedBuilder` |
| `djs-buttons` / `dbtn` | An action row with two buttons |
| `djs-defer` / `ddefer` | `deferReply` then `editReply` |

The snippets read the token from an environment variable, never from code: keep it in `.env` (and
`.env` in `.gitignore`).

No permissions; no code runs. Needs Ember Code with plugin API 0.5 (snippets).
