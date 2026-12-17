# Meld (Laravel for Rust, non-web)

Meld is a Laravel for Rust application template for console and worker workloads: CLI commands,
scheduled tasks, queued jobs, events and listeners, and domain models. It has no web specialization.
It registers no HTTP routes, serves no pages, and builds no frontend assets. The binary always
requires an explicit command; running it without a command, or with `serve`, exits with an error.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, and schema.
  No routing, middleware, or auth guard is registered.
- `src/main.rs` — Binary entry point. Requires a command argument and rejects `serve`.
- `src/console/` — Console commands and the schedule (`inspire` runs hourly as the exemplar).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs (database and services).
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Database migrations (users, cache, and jobs tables).
- `tests/` — Foundation tests (`#[laravel::test]`): console command runs and model factory writes.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test inspire`)
- Run app commands: `laravel <command>` (e.g. `laravel list`, `laravel migrate`, `laravel queue:work`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`

There is no frontend tooling in this template: no Node.js install, no Vite build, and no `npm`
scripts. Do not add them back as part of feature work.

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Put each operation in a focused console command file under `src/console/`, named for the action it performs. Long-running work (queue workers, pollers, scheduled jobs) belongs in commands and jobs, not in a server process this template does not have.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Test console commands through `app.command(...)` with its assertions, test jobs, listeners, and scheduled logic directly in their own test files, and use subsystem fakes (`queue::fake`, `mail::fake`, etc.) where a test needs them. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, console commands, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing tests, database/factory/seeder setup, faking subsystems, and testing jobs, scheduled code, and console commands directly.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
