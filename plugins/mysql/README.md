# MySQL

- **MySQL: Open Shell**: `mysql -h localhost -P 3306 -u root -p [database]` in a terminal tab.
- **MySQL: Run Current SQL File**: runs the active `.sql` file with the client's `source`, and shows
  each statement and its result.
- **MySQL: Dump Database to File**: `mysqldump` of the configured database to `<database>-dump.sql`
  in the open folder.
- **Snippets** in `.sql` files: `createtable`, `select`, `join`, `insert`, `upsert`, `update`,
  `delete`, `index`, `fk`, `transaction`, `createdb`, `createuser`.

**Your password is never stored.** `-p` makes the client ask for it in the terminal each time.

## Settings
In **Settings → Plugins → MySQL**: host, port, user and database. Values that start with `-` or
contain quotes or `;` are refused, so a setting can't turn into a client option.

Works with MariaDB too, as its clients accept the same options.

## Status
Unit-tested (arguments, validation). It has **not been run against a real MySQL server** yet,
because MySQL isn't installed on the machine it was built on.

## Permissions
- **Read files in the open folder** (`workspace.read`).
- **Run programs in a terminal** (`terminal.run`): `mysql` and `mysqldump`, which you see run.
- **Palette commands** (`ui.commands`).

Needs Ember Code with plugin API 0.5.
