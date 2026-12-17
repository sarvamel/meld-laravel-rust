# Installation

Meld is an application template, not a publishable crate (`publish = false` in `Cargo.toml`).
Installation means starting a derived application from this repository and verifying that its
foundation runs.

## Requirements

- Rust 1.99 or newer.
- No Node.js. This template has no frontend tooling.
- The `laravel` CLI is optional. App commands also run as `cargo run -- <command>`.

## Start a derived application

1. Copy or fork this repository under the new application's name.
2. Rename the Cargo package in `Cargo.toml`, keeping the library name `app`, because tests
   import from `app::*`.
3. Set `APP_NAME` in `.env.example` to the new application name.
4. Configure the environment and database:

   ```sh
   cp .env.example .env
   cargo run -- key:generate
   cargo run -- migrate
   ```

   The defaults use SQLite at `storage/app/database.sqlite`, created on first use. Changing
   the database driver is a coordinated change across the Cargo feature, the connection in
   `src/config/database.rs`, `.env.example`, and CI; see the
   [Master Build Specification](../MASTER_BUILD_SPECIFICATION.md).

5. Verify the foundation:

   ```sh
   cargo run -- list
   cargo run -- inspire
   cargo test
   ```

   `list` shows the registered commands, `inspire` prints a quote from the exemplar command,
   and `cargo test` runs the foundation tests.

## What not to add back

Do not re-add HTTP routing, Inertia, session auth, or a Node.js build as part of setting up a
derived application. Those components were removed by decision; see
[Introduction](introduction.md) and the decision log in the Master Build Specification.
