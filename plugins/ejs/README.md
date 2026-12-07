# EJS

Snippets for [EJS](https://ejs.co) templates. Ember Code highlights `.ejs` files as HTML; these
snippets add the template tags. Type a prefix (or press `Ctrl+Space`), then Tab through the placeholders.

In `.ejs` and `.html` files:

| Prefix | Inserts |
|---|---|
| `ejs` | `<%= value %>` (escaped output) |
| `ejsraw` | `<%- html %>` (raw output, for trusted values) |
| `ejscode` · `ejscomment` | `<% code %>` · `<%# comment %>` |
| `ejsinclude` / `include` | `<%- include('partials/header', { title }) %>` |
| `ejsif` · `ejsifelse` | Conditional markup |
| `ejsfor` / `ejseach` | A `forEach` loop around markup |
| `ejspage` / `ejshtml` | A full page with header and footer partials |

In JavaScript and TypeScript files (Express):

| Prefix | Inserts |
|---|---|
| `ejsrender` / `res.render` | A route that renders a view |
| `ejssetup` / `viewengine` | `app.set('view engine', 'ejs')` and the views folder |

No permissions; no code runs. Needs Ember Code with plugin API 0.5 (snippets).
