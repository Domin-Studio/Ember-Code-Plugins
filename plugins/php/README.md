# PHP

- **PHP: Start Development Server**: `php -S localhost:8000 -t .` in a terminal tab. Open
  `http://localhost:8000` in a browser, and close the tab (or press Ctrl+C) to stop it.
- **PHP: Check Syntax of Current File**: `php -l` on the active file.
- **PHP: Run Current File**: `php file.php`.
- **Composer: Install** / **Composer: Update**, when the folder has a `composer.json`.
- **Snippets** in `.php` files: `php` (opening tag with strict types), `echoe` (escaped output),
  `class`, `fn`, `foreach`, `tforeach` / `tif` (template loops and conditions), `match`, `pdo`
  (a MySQL connection with exceptions and real prepared statements), `prepare` (a prepared query),
  `try`, `req`, `json`.

The commands run the file as saved, so save first. HTML and CSS snippets for PHP files come from
the *HTML & CSS Snippets* plugin.

## Settings
In **Settings → Plugins → PHP**: the PHP executable (`php` from PATH, or a path such as
`C:/xampp/php/php.exe`), the server port (default 8000) and the document root (default `.`, or
for example `public`). Ports must be numbers, and the document root must be inside the open folder.

## Status
Unit-tested (settings, server arguments, file detection). It has **not been run against a real PHP
install** yet, because PHP isn't installed on the machine it was built on.

## Permissions
- **Read files in the open folder** (`workspace.read`): to find `composer.json`.
- **Run programs in a terminal** (`terminal.run`): `php` and `composer`, which you see run.
- **Palette commands** (`ui.commands`).

Needs Ember Code with plugin API 0.5.
