# Usage

Meld runs through its binary. Every invocation needs an explicit command; there is no server to
start.

## Commands

| Command | Purpose |
| --- | --- |
| `cargo run -- list` | List every registered command |
| `cargo run -- migrate` | Run database migrations |
| `cargo run -- inspire` | Print an inspiring quote (exemplar command) |
| `cargo run -- queue:work` | Process queued jobs as a long-running worker |
| `cargo run -- schedule:list` | Show scheduled tasks and their next run |
| `cargo run -- schedule:run` | Run due scheduled tasks (invoke once per minute from host cron) |

The `laravel` CLI accepts the same commands (`laravel list`, `laravel migrate`, and so on) when
it is installed.

Running the binary with no command, or with `serve`, exits with an error. That is intentional:
this template has no HTTP server.

## Add a console command

Create one file per command under `src/console/`, declare it in `src/console/mod.rs`, and
annotate the handler with `#[command(...)]`. The `inspire` command is the working exemplar
(`src/console/inspire.rs`):

```rust
use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::foundation::Inspiring;

/// Display an inspiring quote...
#[command("inspire")]
async fn inspire(console: &mut Console, inspiring: Inject<Inspiring>) {
    console.line(inspiring.quote());
}
```

Command parameters define the command input and are parsed into typed values. Consult the
installed framework console guide before using arguments, options, questions, or output helpers;
locate it through the `writing-laravel-rust-apps` skill's docs script.

## Schedule work

Declare scheduled tasks in the `#[schedule::tasks]` function in `src/console/mod.rs`:

```rust
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
```

Keep callbacks thin: point the schedule at a job or a plain async function so the logic can be
invoked and tested directly. In production, run `schedule:run` once per minute from the host
cron, and inspect the result with `schedule:list`.

## Add a model and migration

1. Generate the migration with `cargo run -- make:migration create_posts_table`. Migrations are
   forward-only Rust files in `database/migrations/`; never edit one that has already run in a
   shared environment.
2. Add the model to `src/models/<model>.rs` with its factory (and policy, when the domain needs
   one) in the same file, ordered model, policy, factory. `src/models/user.rs` is the exemplar.
3. Re-export the model from `src/models/mod.rs`.
4. Run `cargo run -- migrate` and verify on a fresh database file.

See the `database-and-models` skill for typed queries, relationships, and factories.

## Events and listeners

The exemplar pair lives in `src/events/mod.rs` and `src/listeners/mod.rs`:

```rust
use laravel::event::Event;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}
```

```rust
use laravel::event::{Event, listener};

use crate::events::ExampleEvent;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}
```

Dispatch events from commands and jobs with the framework event API, and keep small event sets
grouped in one file per folder instead of splitting every type into its own file.

## Queues and jobs

Run workers with `cargo run -- queue:work` under the deployment supervisor. Place job types in
`src/jobs/` and follow the `queues-and-workflows` skill plus the installed `queues.md` guide for
dispatching, retries, and workflow rules. Tests route jobs to the `sync` connection unless
faked.

## Testing

Test commands through `app.command(...)` and test jobs, listeners, and scheduled logic directly,
as in `tests/foundation.rs`:

```rust
#[laravel::test]
async fn the_inspire_command_runs(app: Application) {
    app.command("inspire").await.assert_successful();
}
```

Run the gates from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

See the `testing-laravel-rust-apps` skill for fakes and assertion helpers.
