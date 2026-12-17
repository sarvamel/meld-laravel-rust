# Meld: Master Build Specification

Status: specification of record for this repository, written from the implemented
non-web template on branch `feat/meld-strip-web` (2026-12-17). When this file and
`AGENTS.md` disagree, this file wins for project intent and `AGENTS.md` wins for
day-to-day agent instructions. Keep both in sync when either changes.

## 1. Identity

| Field | Value |
| --- | --- |
| Project name | Meld |
| Repository | `sarvamel/meld-laravel-rust` |
| Origin | Fork of the official `laravel/rust` application skeleton (`0.x` branch), synced by `.github/workflows/sync-upstream.yml` |
| Cargo package | `meld-rust` 0.1.0, library name `app` |
| Application name | `APP_NAME=Meld` |

## 2. Purpose

Meld is an application template for Laravel for Rust programs that run without a web
specialization: console commands, scheduled tasks, queue workers, events and
listeners, and domain models over a database. A new console or worker application
starts by copying this template, renaming it, and adding its own commands, models,
jobs, and migrations.

Non-goals, decided by the operator and enforced in the code:

- No HTTP server. The application registers no routes, and the binary rejects both a
  missing command and the framework `serve` command.
- No web frontend. There is no Inertia, React, Vite, Node.js, or `npm` tooling.
- No session or request authentication. There is no auth guard, login flow, or
  session storage.
- No static web assets. The skeleton `public/` directory is removed.

One residual is framework-internal: `cargo run -- route:list` shows a single
`/_workflow/resume` route registered by the framework for durable workflows. Meld
itself registers no routes.

## 3. Stack

| Layer | Choice |
| --- | --- |
| Framework | `laravel-rust` 0.4, features `database-sqlite`, `redis`, `sqs` |
| Language | Rust, edition 2024, MSRV 1.99 |
| Database | SQLite by default at `storage/app/database.sqlite` |
| Allocator and logging | mimalloc, `tracing` |
| CI | Rust checks only (`.github/workflows/ci.yml`) |

PostgreSQL and MySQL drivers are not compiled in. Changing the default database is an
operator decision: it requires swapping the Cargo feature, the connection in
`src/config/database.rs`, the `.env.example` values, and the CI environment together.

## 4. Runtime model

Every run starts with an explicit command, for example `cargo run -- list`,
`cargo run -- migrate`, or `cargo run -- queue:work`. The entry point in
`src/main.rs` exits with status 1 when no command is given and when the command is
`serve`.

Long-running work uses framework commands under a process supervisor chosen by the
deployment host:

- Queue processing: `queue:work` as a long-running worker process.
- Scheduled tasks: declare them in the `#[schedule::tasks]` function in
  `src/console/mod.rs` and invoke `schedule:run` once per minute from the host cron,
  as documented in the installed framework docs (`docs/deployment.md`).

Which supervisor a derived application deploys with is not decided by this template.

## 5. Implemented foundation

| Area | Implementation |
| --- | --- |
| Configuration | `src/config/database.rs` (SQLite default, env-driven), `src/config/services.rs` (Sentry DSN section) |
| Console | `inspire` command in `src/console/inspire.rs`, scheduled hourly in `src/console/mod.rs` |
| Models | `User` with factory in `src/models/user.rs` (no auth traits) |
| Events | `ExampleEvent` in `src/events/mod.rs` and its listener in `src/listeners/mod.rs` as the exemplar pair |
| Seeder | Default seeder creates one test user (`database/seeders/mod.rs`) |
| Testing | `src/testing.rs` refreshes the database and swaps queue, cache, and workflow stores to in-memory drivers |
| Skills | Non-web agent skills under `.agents/skills/` (database, queues, testing, upgrade, docs discovery); HTTP-related skills and sections are removed |

## 6. Database design

SQLite stores the whole database in one file. The default URL is
`sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal`
in `.env.example`, `src/config/database.rs`, and CI.

| Table | Source | Purpose |
| --- | --- | --- |
| `users` | `0001_01_01_000000_create_users_table.rs` | `id`, `name`, unique `email`, nullable `email_verified_at`, `password`, `remember_token`, timestamps |
| cache tables | `0001_01_01_000002_create_cache_table.rs` (`laravel::cache::tables!()`) | Database-backed cache |
| queue tables | `0001_01_01_000003_create_jobs_table.rs` (`laravel::queue::tables!()`) | Database-backed queues and failed jobs |

Migrations are forward-only. Never edit a migration that has run in a shared
environment; add a new migration instead. Session tables are deliberately absent:
Meld has no sessions.

Derived applications add their own tables with new migrations and their own models.
Domain rules for a derived application belong in that application's own build
specification, not in this template.

## 7. Configuration and environment

`.env.example` is the reference. Defaults: SQLite database, database-backed cache
and queues, `memory` stores only in tests. Redis, SQS, mail, SMS, Slack, AWS, and
Sentry values are optional integrations; with defaults, mail and SMS write to the log.

## 8. Conventions

- Read the version-matched framework docs bundled with the installed `laravel-rust`
  crate before using a framework API. Never guess APIs from Laravel PHP.
- Place work by responsibility: commands in `src/console/`, models in
  `src/models/`, config in `src/config/`, events and listeners in their folders.
  Create a new folder only for a responsibility with no existing home.
- One console command per file, named for its action. Keep a model's factory in the
  model file. Group small event and listener sets instead of splitting every type
  into its own file.
- Write direct, idiomatic Rust with concrete types and shallow structure. No
  speculative repositories or wrapper layers. Comments explain only a non-obvious
  why.
- Test behavior, not the framework: console commands through `app.command(...)`,
  jobs, listeners, and scheduled logic directly, with subsystem fakes where needed.

## 9. Verification gates

A change is complete only when these pass locally:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Runtime claims additionally require running the real binary (for example
`cargo run -- migrate`, `cargo run -- inspire`, `cargo run -- list`). At the time of
this specification, `cargo test` passes the two foundation tests in
`tests/foundation.rs`, and manual runs of `migrate`, `inspire`, and `schedule:list`
succeed against a fresh SQLite file.

## 10. Decision log

| Date | Decision | Reason |
| --- | --- | --- |
| 2026-12-17 | Meld is a fork of the `laravel/rust` skeleton with no web specialization; all web components are removed | Operator direction: the template targets console and worker workloads |
| 2026-12-17 | SQLite is the default database | Operator choice; also lets tests and CI run without a database server |
| 2026-12-17 | The binary rejects a missing command and the `serve` command in `src/main.rs` | Makes "no HTTP server" a property of the application, not a convention |
| 2026-12-17 | `sync-upstream.yml` is retained | Upstream framework fixes still arrive by sync; each sync must be checked for web files creeping back and re-stripped where they do |
| 2026-12-17 | Agent skills under `.agents/skills/` are pruned of HTTP-related material | Operator direction: the `inertia-frontend`, `auth-and-authorization`, and `validation-and-input` skills are removed, and HTTP sections are deleted from the remaining skills so agents are never routed to web patterns |

## 11. Open points

- Deployment supervisor (cron entry, service unit, container) per derived
  application: undecided here by design.
- Whether derived applications keep the `users` exemplar table and seeder: replace
  or remove them when the derived application's domain is specified.
- Any future web need is out of scope for Meld. A web application starts from the
  upstream skeleton instead of re-adding web components here.
