# CLAUDE.md

Small Axum 0.8 REST API for learning Rust, backed by PostgreSQL through sqlx 0.9.

## Setup

`DATABASE_URL` must be set in `.env` (gitignored; `main.rs` loads it with `dotenvy`).
Migrations are not in sqlx's default folder and the app does not run them:

```bash
sqlx migrate run --source src/database/migrations
```

`cargo check` and `cargo build` also need the database, migrated: `query_as!` checks its
SQL against it at compile time, and there is no `.sqlx/` offline cache.

## Commands

```bash
cargo run                    # serves http://127.0.0.1:3000
cargo check
cargo clippy
cargo fmt
cargo test                   # no tests exist yet
cargo test <name>            # run tests matching a name
```

## Architecture

Request flow: `main.rs` -> `routes/` -> `handlers/` -> `commands/` or `queries/`

`main.rs` creates one `PgPool` and stores it in `AppState { db }`. Routers return
`Router<AppState>`; handlers extract `State(state)` and pass `&state.db` down. Commands
and queries take `db: &PgPool`, never `AppState`.

- `routes/`: URL to handler mapping. `create_router()` nests each resource's `router()`.
- `handlers/`: HTTP only (extract input, call one command or query, build the response).
- `commands/`: writes, including input validation. One file per operation.
- `queries/`: reads. `get_user.rs` holds both user reads.
- `database/`: `connect()` for the pool, and `migrations/`.
- `types/`: request, response and domain structs.
- `error.rs`: `AppError`, returned by every layer. Its `IntoResponse` impl sets the
  status and the `{"error": "..."}` body. Propagate it with `?`. `sqlx::Error` converts
  to a generic 500 and the real error is only logged.

`handlers/`, `routes/` and `types/` have one file per resource (`users.rs`).

- New operation: add a file in `commands/` or `queries/`, then `mod x; pub use x::x;` in
  its `mod.rs`, so handlers call `commands::x(...)`. Add a handler and chain its method
  onto the path's `.route()`.
- New resource: also add its handler, route and type files, declare them in each
  `mod.rs`, and add a `.nest(...)` in `routes/mod.rs`.

## Conventions

- Validate in commands, not handlers.
- Do not log names or emails; log the id.
- Create endpoints return `201 Created`.
- Request input has its own type (`NewUser`), separate from `User`; clients never set `id`.
- Emails are trimmed and lowercased before saving, because the `UNIQUE` constraint is
  case-sensitive. A duplicate returns 409 through `AppError::Duplicate`.
- Ids are `i32`, because Postgres `SERIAL` is signed and sqlx has no `u32` for Postgres.
- Pass SQL values with `.bind()` or macro arguments, never `format!`.

## Known gaps

- A name over 50 or an email over 100 characters returns 500 instead of 400.
- `create_user` lowercases the name as well as the email, so "John Doe" is saved as
  "john doe".
- The email regex in `create_user` rejects valid addresses containing `+`, and is
  recompiled on every request.
- `all_users` has no `LIMIT` or `ORDER BY`.
- Malformed JSON and bad path ids get Axum's plain-text error, not the `AppError` body.
- `database/mysql.rs` holds PostgreSQL code despite its name.
- `rand`, `time`, `uuid`, `rust_decimal` and `serde_json` are unused in `src/`.

## Code graph

`graphify-out/` is a generated code map; `.graphifyignore` excludes `target/`. Run
`graphify update .` after structural changes. It does not show calls from handlers to
commands or queries, because it cannot follow the `pub use` re-exports. Check those in
the source. It also skips the `.sql` migrations.
