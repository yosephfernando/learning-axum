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
cargo test                   # needs Postgres running, see Tests
cargo test <name>            # run tests matching a name
```

## Tests

`tests/users.rs` sends requests through the router with `oneshot`, without a server.
`#[sqlx::test(migrations = "src/database/migrations")]` gives each test its own migrated
database, so the `DATABASE_URL` user needs permission to create databases.

## Architecture

Request flow: `main.rs` -> `routes/` -> `handlers/` -> `commands/` or `queries/`

`lib.rs` declares the modules; `main.rs` and `tests/` use them as `learn_axum::...`. Only
`app_state`, `database` and `routes` are public.

`main.rs` creates one `PgPool` and stores it in `AppState { db }`. Routers return
`Router<AppState>`; handlers extract `State(db): State<PgPool>` (through the `FromRef`
impl in `app_state.rs`) and pass `&db` down. Commands and queries take `db: &PgPool`,
never `AppState`.

- `routes/`: URL to handler mapping. `create_router()` nests each resource's `router()`
  and adds the `TraceLayer`. `main.rs` installs the `tracing` subscriber that prints its
  logs; override the default `tower_http=debug` filter with `RUST_LOG`.
- `handlers/`: HTTP only (extract input, call one command or query, build the response).
- `commands/`: writes, including input cleanup and validation. One file per operation.
- `queries/`: reads. `get_user.rs` holds both user reads.
- `database/`: `connect()` for the pool, and `migrations/`.
- `types/`: request, response and domain structs.
- `error.rs`: `AppError`, returned by every layer. Its `IntoResponse` impl sets the
  status and the `{"error": "..."}` body. Propagate it with `?`. `sqlx::Error` converts
  to 409 for a unique violation, 404 for `RowNotFound`, and otherwise a generic 500. The
  real error is only logged. Take `Json` and `Path` as
  `Result<Json<T>, JsonRejection>` and `Result<Path<T>, PathRejection>` and unwrap them
  with `?`, so bad input also gets the `AppError` body.

`handlers/`, `routes/` and `types/` have one file per resource (`users.rs`).

- New operation: add a file in `commands/` or `queries/`, then `mod x; pub use x::x;` in
  its `mod.rs`, so handlers call `commands::x(...)`. Add a handler and chain its method
  onto the path's `.route()`.
- New resource: also add its handler, route and type files, declare them in each
  `mod.rs`, and add a `.nest(...)` in `routes/mod.rs`.

## Conventions

- Declare validation rules with `validator` derives on the input type, and call
  `.validate()` in the command, not the handler. Failures return 422 through
  `AppError::Validation`. Keep `max` lengths equal to the `VARCHAR` sizes.
- Do not log names or emails; log the id.
- Create endpoints return `201 Created`.
- Request input has its own type (`NewUser`), separate from `User`; clients never set `id`.
- Trim names and emails before validating, so blank input is rejected. Emails are also
  lowercased, because the `UNIQUE` constraint is case-sensitive. A duplicate returns 409
  through `AppError::Duplicate`.
- Ids are `i32`, because Postgres `SERIAL` is signed and sqlx has no `u32` for Postgres.
- Pass SQL values with `.bind()` or macro arguments, never `format!`.

## Known gaps

- `all_users` returns only the first 10 users by id; there are no paging parameters.
- `rand`, `regex`, `time`, `uuid` and `rust_decimal` are unused. `serde_json` is used only
  in tests.

## Code graph

`graphify-out/` is a generated code map; `.graphifyignore` excludes `target/`. Run
`graphify update .` after structural changes. It does not show calls from handlers to
commands or queries, because it cannot follow the `pub use` re-exports. Check those in
the source. It also skips the `.sql` migrations.
