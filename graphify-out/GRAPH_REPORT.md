# Graph Report - learn-axum  (2026-12-30)

## Corpus Check
- 19 files · ~1,086 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 2)

## Summary
- 65 nodes · 110 edges · 11 communities (6 shown, 5 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5204eeca`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Error Handling
- User Listing Query
- User Creation Command
- User Routes
- Router Assembly
- mysql.rs
- Cargo Manifest
- Queries Module

## God Nodes (most connected - your core abstractions)
1. `AppError` - 16 edges
2. `AppState` - 11 edges
3. `User` - 9 edges
4. `create_user()` - 8 edges
5. `get_all_users()` - 6 edges
6. `get_user_by_id()` - 6 edges
7. `CreateUserRequest` - 6 edges
8. `CreateUserResponse` - 6 edges
9. `create_user()` - 5 edges
10. `all_users()` - 5 edges

## Surprising Connections (you probably didn't know these)
- `create_user()` --references--> `AppState`  [EXTRACTED]
  src/handlers/users.rs → src/app_state.rs
- `get_all_users()` --references--> `AppState`  [EXTRACTED]
  src/handlers/users.rs → src/app_state.rs
- `get_user_by_id()` --references--> `AppState`  [EXTRACTED]
  src/handlers/users.rs → src/app_state.rs
- `create_user()` --references--> `AppError`  [EXTRACTED]
  src/commands/create_user.rs → src/error.rs
- `main()` --calls--> `connect()`  [EXTRACTED]
  src/main.rs → src/database/mysql.rs

## Import Cycles
- None detected.

## Communities (11 total, 5 thin omitted)

### Community 0 - "Error Handling"
Cohesion: 0.24
Nodes (5): AppError, BadRequest, Internal, NotFound, ErrorBody

### Community 1 - "User Listing Query"
Cohesion: 0.36
Nodes (3): create_user(), get_all_users(), get_user_by_id()

### Community 2 - "User Creation Command"
Cohesion: 0.33
Nodes (4): create_user(), CreateUserRequest, CreateUserResponse, NewUser

### Community 3 - "User Routes"
Cohesion: 0.24
Nodes (4): AppState, main(), create_router(), router()

### Community 4 - "Router Assembly"
Cohesion: 0.29
Nodes (5): Architecture, Code graph, Commands, Conventions, Known gaps

### Community 10 - "Queries Module"
Cohesion: 0.67
Nodes (3): all_users(), user_by_id(), User

## Knowledge Gaps
- **3 isolated node(s):** `learn-axum`, `BadRequest`, `NotFound`
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 23 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **5 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppState` connect `User Routes` to `User Listing Query`?**
  _High betweenness centrality (0.319) - this node is a cross-community bridge._
- **What connects `learn-axum`, `BadRequest`, `NotFound` to the rest of the system?**
  _3 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Why does `AppError` connect `Error Handling` to `User Listing Query`, `User Creation Command`, `Queries Module`?**
  _High betweenness centrality (0.249) - this node is a cross-community bridge._
- **Why does `main()` connect `User Routes` to `mysql.rs`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._