# Introduction

Meld is an application template for [Laravel for Rust](https://laravel.com/rust/docs) programs
that run without a web specialization: console commands, scheduled tasks, queue workers, events
and listeners, and domain models over a database. It is a fork of the official `laravel/rust`
skeleton with every web component removed.

Think of Meld as Laravel after someone melted it down and let some of it spill. The web parts ran
off first. What stayed in the pot works without a browser: commands, queues, schedules, events,
and jobs. If you came here to build a website, put the pot back and use Laravel itself.

The binary always requires an explicit command. Running it without a command, or with `serve`,
exits with an error instead of starting an HTTP server. There are no routes, no pages, no session
auth, and no frontend build in this template.

## Why it exists

The upstream skeleton is a full-stack web application. A console program or a queue worker copied
from it inherits routes, Inertia pages, session middleware, and a Node.js build pipeline that the
program will never use. Meld removes that specialization once, in the template, so each derived
application starts from only the parts it runs: configuration, migrations, models, cache, queues,
events, scheduled tasks, and commands.

## What Meld owns and does not own

Meld owns the application foundation: database and service configuration, the `users`, cache, and
queue migrations, the example `User` model and seeder, the example `inspire` command with its
hourly schedule, the example event and listener pair, and the test harness.

Meld does not own any domain feature. Domain rules, tables, and commands belong to the application
derived from this template, and that application's own build specification records them. If a
future application needs a web interface, it starts from the upstream skeleton instead of adding
web components back here.

One route remains visible in `route:list`: `/_workflow/resume`, registered by the framework for
durable workflows. Meld itself registers no routes.

## Foundation at a glance

| Area | Implementation |
| --- | --- |
| Configuration | `src/config/database.rs`, `src/config/services.rs` |
| Console | `inspire` command and hourly schedule in `src/console/` |
| Models | `User` with factory in `src/models/user.rs` |
| Events | `ExampleEvent` and its listener in `src/events/` and `src/listeners/` |
| Database | SQLite by default, migrations in `database/migrations/` |
| Tests | `tests/foundation.rs`, harness in `src/testing.rs` |

Next: [Installation](installation.md), then [Usage](usage.md). The complete specification of
record is the [Master Build Specification](../MASTER_BUILD_SPECIFICATION.md).
