# Parity harness

Runs the PHP package at the pinned version and records what it returns, so the Rust tests can assert the same output.

- `cases/<name>.php` returns `function (Illuminate\Foundation\Application $app) { ... }`. Return anything JSON-serializable.
- `providers.php` lists the service providers to register.
- `lib.php` has the helpers for cases that need a database: `parity_connect($app)` (empties the throwaway MySQL), `parity_create_users()`, `parity_migrate($app, $path)` and `parity_describe($table)` (columns, indexes and foreign keys as MySQL reports them). Start a case with `require_once dirname(__DIR__) . '/lib.php';`.
- `./run.sh` (or `./run.sh <case>`) writes `fixtures/<name>.json`. Needs Docker; nothing else. It builds `Dockerfile` (PHP 8.3 CLI), runs `composer install` (the only step with network access), then runs the cases with `--network none` against in-memory SQLite.
- Rust tests read a fixture with `common::fixture("<name>")`.

Fixtures are committed and frozen at the pinned version. Regenerate them only when bumping that version, and review the diff.
