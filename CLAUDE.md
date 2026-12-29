# CLAUDE.md

Small Axum 0.8 REST API for learning Rust. There is no database: queries return
hardcoded users and creating a user saves nothing.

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

- `routes/`: URL to handler mapping. `create_router()` nests each resource's `router()`.
- `handlers/`: HTTP only (extract input, call one command or query, build the response).
- `commands/`: writes, including input validation. One file per operation.
- `queries/`: reads. One file per operation.
- `types/`: request, response and domain structs.
- `error.rs`: `AppError`, returned by every layer. Its `IntoResponse` impl sets the
  status and the `{"error": "..."}` body. Propagate it with `?`.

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

## Known gaps

- `create_user` returns a random `u32` id as a placeholder until a database generates it.
- The email regex in `create_user` rejects valid addresses containing `+`, and is
  recompiled on every request.
- `queries/get_user.rs` holds `all_users`, which returns a list, not one user.
- Malformed JSON gets Axum's plain-text error, not the `AppError` JSON body.
- `src/app_state.rs` and `src/shared/` are empty placeholders for a planned MySQL
  connection, not declared in `main.rs`.

## Code graph

`graphify-out/` is a generated code map; `.graphifyignore` excludes `target/`. Run
`graphify update .` after structural changes. It does not show calls from handlers to
commands or queries, because it cannot follow the `pub use` re-exports. Check those in
the source.
