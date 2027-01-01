# Graph Report - learn-axum  (2027-01-01)

## Corpus Check
- Corpus is ~1,976 words - fits in a single context window. You may not need a graph.

## Summary
- 124 nodes · 257 edges · 9 communities (6 shown, 3 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 6 edges (avg confidence: 0.87)
- Token cost: 66,257 input · 0 output

## Community Hubs (Navigation)
- User Operations and Conventions
- App Setup and Routing
- API Integration Tests
- Error Handling
- Project Docs and Setup
- User HTTP Handlers
- Database Connection

## God Nodes (most connected - your core abstractions)
1. `AppError` - 23 edges
2. `User` - 11 edges
3. `app()` - 11 edges
4. `AppState` - 9 edges
5. `create_user()` - 9 edges
6. `get_all_users()` - 9 edges
7. `post_user()` - 8 edges
8. `create_user()` - 7 edges
9. `get_user_by_id()` - 7 edges
10. `all_users()` - 7 edges

## Surprising Connections (you probably didn't know these)
- `JSON Error Body` --conceptually_related_to--> `ErrorBody`  [INFERRED]
  CLAUDE.md → src/error.rs
- `User List Limit` --references--> `all_users()`  [EXTRACTED]
  CLAUDE.md → src/queries/get_user.rs
- `i32 Ids` --conceptually_related_to--> `User`  [INFERRED]
  CLAUDE.md → src/types/users.rs
- `Input Normalization` --conceptually_related_to--> `create_user()`  [INFERRED]
  CLAUDE.md → src/commands/create_user.rs
- `Validation in Commands` --conceptually_related_to--> `create_user()`  [INFERRED]
  CLAUDE.md → src/commands/create_user.rs

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Migrated Database Prerequisites** — claude_database_url, claude_sqlx_migrations, claude_compile_time_sql_checking, claude_isolated_test_databases [INFERRED 0.85]
- **User Input Handling** — claude_separate_input_type, claude_input_normalization, claude_validation_in_commands, claude_json_error_body [INFERRED 0.85]

## Communities (9 total, 3 thin omitted)

### Community 0 - "User Operations and Conventions"
Cohesion: 0.14
Nodes (10): Conventions, create_user(), Validation, all_users(), user_by_id(), CreateUserRequest, CreateUserResponse, NewUser (+2 more)

### Community 1 - "App Setup and Routing"
Cohesion: 0.11
Nodes (6): Architecture, Request Tracing, AppState, PgPool, create_router(), router()

### Community 2 - "API Integration Tests"
Cohesion: 0.26
Nodes (12): app(), assert_bad_request_with_json_error(), bad_pagination_is_rejected(), bad_path_id_returns_json_error(), blank_name_is_rejected(), create_user_normalizes_input(), duplicate_email_returns_409(), get() (+4 more)

### Community 3 - "Error Handling"
Cohesion: 0.26
Nodes (6): AppError, Duplicate, Internal, NotFound, Rejection, ErrorBody

### Community 4 - "Project Docs and Setup"
Cohesion: 0.17
Nodes (11): Code graph, Commands, DATABASE_URL, Graphify Code Map, Known gaps, Setup, sqlx Migrations, Tests (+3 more)

### Community 5 - "User HTTP Handlers"
Cohesion: 0.33
Nodes (3): create_user(), get_all_users(), get_user_by_id()

## Knowledge Gaps
- **1 isolated node(s):** `learn-axum`
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 23 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppError` connect `Error Handling` to `User Operations and Conventions`, `User HTTP Handlers`?**
  _High betweenness centrality (0.203) - this node is a cross-community bridge._
- **What connects `learn-axum` to the rest of the system?**
  _1 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `User Operations and Conventions` be split into smaller, more focused modules?**
  _Cohesion score 0.13675213675213677 - nodes in this community are weakly interconnected._
- **Why does `Architecture` connect `App Setup and Routing` to `Error Handling`, `Project Docs and Setup`, `Database Connection`?**
  _High betweenness centrality (0.163) - this node is a cross-community bridge._
- **Should `App Setup and Routing` be split into smaller, more focused modules?**
  _Cohesion score 0.11384615384615385 - nodes in this community are weakly interconnected._
- **Why does `Layered Request Flow` connect `App Setup and Routing` to `User Operations and Conventions`, `User HTTP Handlers`?**
  _High betweenness centrality (0.144) - this node is a cross-community bridge._