# Takt · Laravel Rust

This application uses Laravel Rust, PostgreSQL, Vue 3, Inertia, TypeScript, Vite and Tailwind CSS. The project layout below takes precedence over examples in the upstream skeleton skills.

## Start here

Read the relevant guides bundled with the version in Cargo.lock. Locate them from the repository root with `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`. With the local Docker development setup, the script can copy the guides from `takt-build` into the ignored `target/framework-docs` directory. Start with `documentation.md`.

- `src/main.rs` starts the app library. `src/app.rs` registers services, middleware, ticks and routes.
- `src/routes/`, `src/http/handlers/`, `src/http/middleware/` and `src/http/guards.rs` define the HTTP contract, role checks and token authentication.
- `src/config/` holds framework settings. The booking event in `src/events/` triggers a listener under `src/listeners/` after commit.
- `src/accounts.rs` manages roles and sessions. `src/bookings.rs` handles bookings, and `src/schedule.rs` evaluates Moscow time slots.
- `src/models/` defines the models. Use the typed model API and query builder. Add forward migrations under `database/migrations`.
- `src/webhooks/` handles outgoing delivery and the external confirmation API. Read `tasks.md` and `http-client.md`. Preserve the single POST attempt per event, independent confirmation and retrieval of unconfirmed events.
- `resources/js/app.ts`, `resources/js/pages/Calendar.vue` and `resources/js/style.css` are the Vue entry point, page and styles. Keep the desktop layout.
- Keep secrets out of logs, commits and browser responses.

## Verification

Run `cargo fmt --check`, `cargo test --locked` and `cargo clippy --locked --all-targets --no-deps -- -D warnings`. In the local development setup, prefix each Rust command with `docker exec takt-build`. Check Vue with `npm run types:check` and build with `npm run build`. Run `cargo fmt --check` and verify migration formatting with `rustfmt --edition 2024 --check database/migrations/*.rs` on Linux. The integration test `node smoke.mjs` creates records, so use an isolated test instance via `BASE_URL`.

## Skills

Read the matching SKILL.md under `.agents/skills/` for the task.

- `writing-laravel-rust-apps` covers version-matched docs, backend conventions and application structure.
- `database-and-models` covers typed queries, models and schema migrations.
- `validation-and-input` covers request validation.
- `auth-and-authorization` covers sessions, roles and policies.
- `queues-and-workflows` covers background processing and events.
- `testing-laravel-rust-apps` covers framework tests and fakes.
- `inertia-frontend` covers this project's Vue adapter and asset build.
- `ai-sdk` and `upgrading-laravel-rust` cover optional integrations and upgrades.

Adapted from laravel/rust at 2b82562. See `.agents/LICENSE.md`.
