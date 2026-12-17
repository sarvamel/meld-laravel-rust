---
name: testing-laravel-rust-apps
description: Writes straightforward, high-signal tests for Laravel for Rust applications using console command tests, subsystem fakes, and direct tests for jobs, listeners, and scheduled logic. Use when adding or updating tests under tests/.
---

# Testing Laravel for Rust Applications

Meld has no HTTP layer, so tests never send requests. Command behavior is tested
through `app.command(...)`, and jobs, listeners, and scheduled logic are tested
directly.

Consult `<docs>/testing.md` (found via `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`) and the `# Testing` section of any subsystem guide (`queues.md`, `mail.md`, `events.md`, `notifications.md`, `filesystem.md`) for exact assertion methods.

## Core Testing Philosophy

- Test your application, never the framework. Assume built-in validation rules, queue workers, and `schedule:run` work—do not write tests that manually invoke `schedule:run` or verify framework internals.
- Lead with console command tests. Execute real commands through `app.command(...)`, fake side-effect subsystems, and assert the exit status, output, database state, and dispatched work.
- Test jobs, listeners, and scheduled logic directly in their own test files. Organize scheduled tasks so the underlying job or function can be called directly in a dedicated test file rather than through the scheduler.
- Test observable behavior with the real test database (never mock the query builder) and framework fakes. Create test records inline with named factory states (e.g., `User::factory().unverified().create()`), and prefer real tests over throwaway verification scripts.

## 1. Console Command Tests

Put command tests in `tests/` organized by command or feature. Use `laravel::testing::prelude::*` and `#[laravel::test]`.

Each test gets an isolated `Application` and (with `refresh_database()` in `src/testing.rs`) an isolated database that rolls back automatically.

```rust
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_inspire_command_runs(app: Application) {
    app.command("inspire").await.assert_successful();
}
```

Call `app.command(...)` to execute a console command with its arguments, capture its output, and assert on both the exit status and output streams. Status messages write to stderr, so verify them with `assert_error_output_contains`; verify stdout output (from `line` and tables) with `assert_output_contains`. You may also assert absence with `assert_output_missing`, `assert_error_output_missing`, and `assert_no_output`.

To simulate interactive user input, chain `expects_question`, `expects_confirmation`, or other `expects_` helpers before awaiting the command.

Database assertions: `app.assert_database_has`, `assert_database_missing`, `assert_database_count`, `assert_model_exists`, `assert_model_missing`, or query the model directly and use `assert_eq!`.

## 2. Database, Factories & Seeders

- Always keep `refresh_database()` enabled in `src/testing.rs`. Every test runs in a rolled-back transaction on an isolated database copy, so never write manual table-cleanup code or create tables inside tests (define schema changes in migrations).
- Never hardcode auto-increment IDs like `1` in assertions—transaction rollbacks do not reset database sequences, so always reference the created model's actual `id`.
- Create per-test records inline using model factories and named states (e.g., `User::factory().unverified().create().await?`, `Post::factory().for_(Post::user, &user).count(3).create().await?`) so each test clearly shows the data it depends on. Keep each model's factory in the same file as the model.
- Use `app.seed(seeders::posts).await` only when a test needs a larger fixture graph, and use `seed_once(crate::seeders::roles)` in `src/testing.rs` when almost every test needs shared baseline reference data.

## 3. Faking Subsystems

Always bind the fake handle to a named variable—never `let _ = mail::fake();`, which drops the guard immediately and disables the fake.

| Subsystem | Fake |
| --- | --- |
| Queues | `let queue = queue::fake();` |
| Mail | `let mail = mail::fake();` |
| Notifications | `let notifications = notification::fake();` |
| Events | `let events = event::fake();` |
| File storage | `let disk = storage::fake("public")?;` |
| Feature flags | `feature::fake(features::new_api, true);` (pins the flag, no handle) |
| Processes | `let process = process::fake();` |

Prefer faking notifications as a whole (`notification::fake()`) rather than faking individual delivery channels like SMS or Slack separately. For custom application services bound in the container, use `app.swap(MyService::fake())` or `app.swap_as(...)` before invoking commands or jobs.

## 4. Testing Jobs, Listeners, and Scheduled Code Directly

Keep job, listener, and scheduled-task tests in focused files directly under `tests/`, such as `tests/process_post_job.rs`.

If you group tests in a subdirectory, declare each file as a module in the group's `main.rs`. For example, to include `tests/jobs/process_post.rs` and `tests/jobs/send_email.rs`, add the following to `tests/jobs/main.rs`:

```rust
mod process_post;
mod send_email;
```

Cargo discovers `tests/jobs/main.rs` as the `jobs` test target without any changes to `Cargo.toml`. Run `cargo test --test jobs` to run the group or `cargo test --test jobs process_post::` to run just the `process_post` module.

### Jobs

Invoke a single job attempt directly with `app.job(...)` and assert its outcome and side effects:

```rust
use app::jobs::ProcessPost;
use app::models::Post;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn processing_a_post_publishes_it(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let mail = mail::fake();

    app.job(ProcessPost { post: post.clone() })
        .await
        .assert_succeeded();

    let post = Post::find_or_fail(post.id).await?;
    assert!(post.published_at.is_some());
    mail.assert_nothing_sent();

    Ok(())
}
```

Available job outcome assertions: `assert_succeeded`, `assert_released`, `assert_released_after`, `assert_deleted`, `assert_failed`, `assert_failed_with::<E>()`. Use `.attempt(n)` when testing retry-dependent behavior.

### Scheduled Tasks & Domain Actions

Never invoke `schedule:run` in tests. Instead, have your schedule dispatch a job or call a plain async function/service, and invoke that job (`app.job(...)`) or function directly inside a `#[laravel::test]` with `_app: Application` (or `app: Application` if you call `app.job(...)`, `app.travel(...)`, or `app.resolve::<T>()`).

### Time-Dependent Behavior

Use `app.travel(25.hours())`, `app.travel_to(...)`, `app.freeze_time()`, or `app.freeze_second()` instead of sleeping.

## Running Tests

```sh
cargo test
cargo test the_inspire_command_runs
```
