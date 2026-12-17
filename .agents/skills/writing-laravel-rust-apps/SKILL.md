---
name: writing-laravel-rust-apps
description: Builds and refactors Laravel for Rust application code using the installed framework's Markdown documentation and idiomatic Laravel for Rust patterns. Use when adding features, console commands, models, migrations, validation, jobs, mail, events, scheduling, or any console or worker application code.
---

# Writing Laravel for Rust Applications

Meld is a non-web application: it registers no HTTP routes, serves no pages, and
builds no frontend. Do not add routing, handlers, middleware, Inertia, views, or
session auth to this application.

## 1. Consult the Installed Framework Docs

The `laravel-rust` crate bundles the complete Markdown documentation for the exact version this application depends on. Always check the relevant guide before using or changing a framework API—never guess from Laravel PHP or other Rust frameworks.

Locate the docs directory for this project:

```sh
node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs
```

Start with `<docs>/documentation.md` for the full table of contents, or open the guide you need directly:

| Topic | Guide |
| --- | --- |
| App layout, config, prelude | `structure.md`, `configuration.md`, `prelude.md` |
| Validation & errors | `validation.md`, `errors.md` |
| Models, relationships, factories, queries, migrations | `models.md`, `model-relationships.md`, `factories.md`, `queries.md`, `migrations.md`, `pagination.md` |
| Queues, events, mail, notifications, scheduling, workflows | `queues.md`, `events.md`, `mail.md`, `notifications.md`, `scheduling.md`, `workflows.md` |
| Cache, storage, rate limiting | `cache.md`, `filesystem.md`, `rate-limiting.md` |
| Time, strings, console commands | `time.md`, `strings.md`, `console.md` |
| Testing | `testing.md` |

Guides for web-only subsystems (routing, handlers, middleware, requests, responses,
auth, sessions, Inertia, views) do not apply to this application. Do not follow them.

## 2. Code Philosophy & File Organization

Write idiomatic Rust guided by Laravel's emphasis on clarity and developer ergonomics:

- Before writing code, check sibling files (nearby commands, jobs, models, tests) and follow the application's established patterns rather than introducing a second way to do the same job.
- Name types with domain nouns, operations with verbs, and predicates with `is_`, `has_`, `can_`, or `should_` (`Post::published()`, `send_welcome_email`, `is_expired`) rather than generic or abbreviated names (`process`, `handle_data`, `mgr`). Keep function names short when the module or receiver already supplies the context.
- Put high-level operations first, followed by the private helpers they call so files read top-down rather than alphabetically. Keep code in its owning domain and avoid catch-all `helpers`, `common`, or `utils` modules.
- Extract a helper function or method when its name clarifies the caller, isolates a meaningful policy or decision, removes real duplication, or marks a distinct boundary. Do not extract mechanically to hit a line limit, and keep ordered steps together when splitting them would hide sequencing or force passing a bundle of intermediate state—ask whether the caller becomes a clearer explanation or merely shorter.
- Prefer direct model queries, concrete types, and visible control flow over speculative abstractions. Use early-return guards and `?` to keep the main path flat, keep explicit `match`/`if` branches when they read clearer than dense expressions, and avoid repository traits or manager wrappers unless there is a real, immediate need.
- Use single blank lines like paragraphs to separate logical phases (setup, guards, main work, final return), keeping tightly related lines together and avoiding blank lines immediately inside blocks.
- Use comments sparingly—almost never. Let clear names and small functions explain the code; never write comments that narrate what a block does. When a rare `//` implementation comment is genuinely warranted for a non-obvious *why* (such as an external API quirk or subtle invariant), prefer a concise single line ending with `...`.
- Be disciplined about creating new folders and files—split a module when it holds distinct responsibilities, not when it crosses a line count, and remember Rust doesn't require one type per file:
  - Keep a model, its model-specific enums, its authorization policy, and its factory together in the same model file (e.g., `src/models/post.rs`), ordered top-down as model, then policy, then factory.
  - Group related events by domain in a single file; if an app only has a handful of events or listeners, keeping them in one `events` or `listeners` file is completely fine. Split into domain files only when a file actually grows large.
  - Stick to the skeleton's directory structure and organize neatly by domain; don't create unsolicited documentation files.

### Where Things Live

| Thing | Location |
| --- | --- |
| Custom validation rules | Inline in the file that uses them if used once; `src/rules.rs` or `src/rules/` if reused |
| Models, factories & policies | `src/models/` (keep each model's factory, enums, and policy in the model's file) |
| Reusable domain actions | `src/actions/` (group by domain as it grows, e.g., `src/actions/billing/`) |
| Queued jobs & job middleware | `src/jobs/` |
| Workflows | `src/workflows/` |
| Mailables | `src/mail/` |
| Notifications | `src/notifications.rs` (or `src/notifications/` if many) |
| Events & listeners | `src/events/` and `src/listeners/` |
| Feature flags | `src/features.rs` |
| Console commands & schedule | `src/console/` (`src/console/mod.rs` for the schedule) |
| Container services & API clients | `src/services/` |
| Shared value objects, enums, custom errors & custom drivers | `src/support/` (organized by domain when needed, e.g., `src/support/billing/`) |

## 3. Commands, Actions & Jobs

Each operation lives in a focused console command file under `src/console/`, named for
the action it performs. Push reusable multi-step domain operations into single-purpose
actions under `src/actions/` (grouped by domain as needed, e.g.,
`src/actions/billing/`), and push external calls or slow side effects into jobs
(`src/jobs/`) or services (`src/services/`) rather than growing command bodies.

### Action Functions

When a multi-step domain operation is reused across commands, jobs, or listeners—or
would make a command noisy—extract a plain async function under `src/actions/` (or a
domain submodule like `src/actions/billing/`). Write a direct function rather than
wrapping it in an empty struct, and drop the repeated noun when grouping by domain so
call sites read cleanly (e.g., `actions::posts::publish(post)` rather than
`actions::posts::publish_post(post)`):

```rust
// src/actions/posts.rs
use laravel::model::update;

use crate::events::PostPublished;
use crate::models::Post;

pub async fn publish(mut post: Post) -> laravel::Result<Post> {
    update!(post { published_at: laravel::now() }).await?;

    PostPublished { post_id: post.id }.dispatch().await?;

    Ok(post)
}
```

Then call it cleanly from a command, job, or listener:

```rust
// src/console/publish_post.rs
use laravel::console::{Console, command};

use crate::actions;
use crate::models::Post;

#[command("posts:publish")]
async fn publish_post(console: &mut Console, id: u64) -> laravel::Result<()> {
    let post = Post::find_or_fail(id).await?;

    actions::posts::publish(post).await?;
    console.line("Post published.");

    Ok(())
}
```

## 4. Organizing Scheduled Work & Background Jobs

Keep scheduled task callbacks thin: point the scheduler at a job or a plain async function/service method so the underlying logic can be invoked and tested directly without going through the scheduler.

## 5. Queries, Security & Framework Idioms

- Eager load relationships when displaying lists, use relationship counts (`with_count`) instead of loading full relations just to count them, chunk large datasets, and always pair pagination with a deterministic `ORDER BY` (including a unique tie-breaker like `id` when needed).
- Authentication is not authorization, and validation is not authorization—explicitly authorize protected actions via policies or gates. Never interpolate untrusted input into raw SQL (always bind parameters and allow-list user-chosen values), and read environment variables through `src/config/` rather than scattering env reads in commands.
- Prefer `use laravel::prelude::*;` in application code; check `<docs>/prelude.md` for what's included.
- Always read the current time via `laravel::now()` (not `SystemTime::now()` or `ZonedDateTime::now()`) so tests can control time with `app.travel(...)`.
- Pass readable duration helpers like `5.minutes()`, `30.seconds()`, `24.hours()`.
- Optional framework capabilities (`database-postgres`, `database-sqlite`, `database-mysql`, `redis`, `sqs`, `s3`, `ses`, `search`, `opentelemetry`) are Cargo features on `laravel-rust` in `Cargo.toml`. Check `Cargo.toml` before using an optional driver.
- Keep `[lib] name = "app"` in `Cargo.toml`; tests import application types from `app::*`.
- Register migrations and providers in `src/app.rs`. Meld registers no routes, middleware, or auth guards.
