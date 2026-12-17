# Releasing

Meld is an application template with `publish = false` in `Cargo.toml`. It is not published to
crates.io, and no registry publish step exists for this repository. Releasing Meld means landing
verified changes on the template branch through a pull request.

## Before merging a change

Run the full local gates:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Then smoke-test the real binary against a fresh environment file and database:

```sh
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
cargo run -- list
cargo run -- inspire
cargo run -- schedule:list
```

Remove the local `.env` and SQLite files afterwards; neither belongs in a commit.

## Strip audit

Meld's defining trait is the absence of web components. Before merging, confirm none crept back:

```sh
test ! -d src/http && test ! -d src/routes && test ! -d resources && test ! -f package.json
grep -rni "inertia" src tests .agents/skills || true
```

The grep may still match the policy sentences that state Meld has no HTTP layer. Anything that
adds routes, handlers, middleware, views, or frontend tooling fails this audit.

## Upstream syncs and framework upgrades

`.github/workflows/sync-upstream.yml` keeps this fork in step with the upstream skeleton. Each
sync is a merge that can reintroduce web files from the skeleton. After resolving a sync,
re-run the strip audit above and remove any web components that returned before merging.

To upgrade `laravel-rust`, follow the `upgrading-laravel-rust` skill: read the bundled upgrade
guide for the new version, bump the requirement in `Cargo.toml`, confirm feature names such as
`database-sqlite` still exist, then run the gates and smoke tests above. Record the version
change in the Master Build Specification decision log in the same change.

## Merging

Work lands by pull request against the `0.x` branch. Do not commit directly to `0.x`. Keep the
pull request scoped: template changes, derived-application changes, and specification changes
each land on their own branch.
