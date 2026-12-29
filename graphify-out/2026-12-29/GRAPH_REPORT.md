# Graph Report - learn-axum  (2026-12-29)

## Corpus Check
- Corpus is ~438 words - fits in a single context window. You may not need a graph.

## Summary
- 43 nodes · 65 edges · 12 communities (3 shown, 9 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Error Handling
- User Listing Query
- User Creation Command
- User Routes
- Router Assembly
- Server Entry Point
- Cargo Manifest

## God Nodes (most connected - your core abstractions)
1. `AppError` - 13 edges
2. `User` - 8 edges
3. `create_user()` - 7 edges
4. `CreateUserRequest` - 6 edges
5. `CreateUserResponse` - 6 edges
6. `create_user()` - 5 edges
7. `get_all_users()` - 5 edges
8. `get_all_users()` - 4 edges
9. `create_router()` - 4 edges
10. `main()` - 2 edges

## Surprising Connections (you probably didn't know these)
- `create_user()` --references--> `AppError`  [EXTRACTED]
  src/commands/users.rs → src/error.rs
- `create_user()` --references--> `AppError`  [EXTRACTED]
  src/handlers/users.rs → src/error.rs
- `get_all_users()` --references--> `AppError`  [EXTRACTED]
  src/handlers/users.rs → src/error.rs
- `get_all_users()` --references--> `AppError`  [EXTRACTED]
  src/queries/users.rs → src/error.rs
- `main()` --calls--> `create_router()`  [EXTRACTED]
  src/main.rs → src/routes/mod.rs

## Import Cycles
- None detected.

## Communities (12 total, 9 thin omitted)

### Community 0 - "Error Handling"
Cohesion: 0.24
Nodes (5): AppError, BadRequest, Internal, NotFound, ErrorBody

### Community 1 - "User Listing Query"
Cohesion: 0.39
Nodes (3): get_all_users(), get_all_users(), User

### Community 2 - "User Creation Command"
Cohesion: 0.43
Nodes (4): create_user(), create_user(), CreateUserRequest, CreateUserResponse

## Knowledge Gaps
- **4 isolated node(s):** `learn-axum`, `BadRequest`, `NotFound`, `Internal`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 17 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppError` connect `Error Handling` to `User Listing Query`, `User Creation Command`?**
  _High betweenness centrality (0.161) - this node is a cross-community bridge._
- **What connects `learn-axum`, `BadRequest`, `NotFound` to the rest of the system?**
  _4 weakly-connected nodes found - possible missing edges._
- **Why does `User` connect `User Listing Query` to `User Creation Command`?**
  _High betweenness centrality (0.031) - this node is a cross-community bridge._
- **Why does `create_router()` connect `Router Assembly` to `User Routes`, `Server Entry Point`?**
  _High betweenness centrality (0.026) - this node is a cross-community bridge._