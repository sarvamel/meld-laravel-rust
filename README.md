<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-meld-laravel-dark.svg">
    <img src="assets/logo-meld-laravel.svg" alt="Meld — Laravel for Rust" width="520">
  </picture>
</p>

# About Meld

Meld is a Laravel for Rust application template for console and worker workloads. It is a fork of
the `laravel/rust` skeleton with the web specialization removed: no HTTP routes, no Inertia or
frontend build, no session auth, and no server entry point. What remains is the application
foundation for command-line programs: configuration, database migrations and models, cache, queues,
events and listeners, scheduled tasks, and console commands.

Think of Meld as Laravel after someone melted it down and let some of it spill. The web parts ran
off first. What stayed in the pot works without a browser: commands, queues, schedules, events,
and jobs. If you came here to build a website, put the pot back and use Laravel itself.

The binary always requires an explicit command. Running it without a command, or with `serve`,
exits with an error instead of starting an HTTP server.

Documentation: [Introduction](docs/introduction.md) · [Installation](docs/installation.md) ·
[Usage](docs/usage.md) · [Releasing](docs/releasing.md) ·
[Master Build Specification](MASTER_BUILD_SPECIFICATION.md)

## What Meld owns and does not own

Meld owns the application foundation described above: configuration, migrations, the example
console command and schedule, the example model and seeder, events and listeners, and the test
harness. Meld does not own any domain feature. Domain rules, tables, and commands belong to the
application derived from this template, and that application's own build specification records
them.

## Stack

| Layer | Choice |
| --- | --- |
| Framework | `laravel-rust` 0.4 with the `database-sqlite`, `redis`, and `sqs` features |
| Language | Rust, edition 2024, MSRV 1.99 |
| Database | SQLite by default, at `storage/app/database.sqlite` |
| Runtime | mimalloc allocator and `tracing` |

There is no frontend tooling in this template: no Node.js install, no Vite build, and no `npm`
scripts.

## Requirements

- Rust 1.99 or newer.
- The `laravel` CLI is optional. App commands also run as `cargo run -- <command>`.

## Quick start

```sh
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
cargo run -- list
cargo run -- inspire
```

Publish a queue worker with `cargo run -- queue:work`, and inspect the schedule with
`cargo run -- schedule:list`. The hourly `inspire` task in `src/console/mod.rs` is the schedule
exemplar: copy its shape for real recurring work, and run the scheduler from your deployment
supervisor (for example, a timer that invokes the binary's schedule command on the host).

## Commands

| Command | Purpose |
| --- | --- |
| `cargo run -- list` | List every registered command |
| `cargo run -- migrate` | Run database migrations |
| `cargo run -- queue:work` | Process queued jobs |
| `cargo run -- inspire` | Print an inspiring quote (exemplar command) |
| `cargo test` | Rust test suite |
| `cargo clippy --all-targets -- -D warnings` | Clippy with warnings as errors |
| `cargo fmt` / `cargo fmt --check` | Format / verify formatting |

CI runs the Rust checks only: formatting, Clippy, and `cargo test`
(`.github/workflows/ci.yml`).

## Project layout

```text
src/
  app.rs                application configuration, migrations, and schema
  main.rs               binary entry point (requires a command, rejects `serve`)
  console/              commands and schedule (inspire)
  models/               models and factories (User)
  config/               database and service configuration
  events/, listeners/   application events and listeners
  testing.rs            test application setup
database/
  migrations/           users, cache, and queue tables
  seeders/              default seeder (test user)
tests/                  foundation tests (console command, model factory)
storage/
  app/                  SQLite database file
  logs/                 log output
```

## Configuration

`.env.example` documents every variable. The defaults use SQLite with database-backed cache and
queues:

```dotenv
APP_NAME=Meld
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal
CACHE_STORE=database
QUEUE_CONNECTION=database
```

Redis, SQS, Resend, Telnyx, Slack, and AWS values are optional; the default mail and SMS drivers
write to the log. Git ignores `.env`, `target`, and log files.

## Tests

- `tests/foundation.rs` checks that the `inspire` command runs successfully through
  `app.command(...)` and that the `User` factory creates a record.

Run `cargo test`. The test application refreshes the database and switches the queue, cache, and
workflow stores to in-memory drivers (`src/testing.rs`).

## License

MIT. See `LICENSE.md`.
