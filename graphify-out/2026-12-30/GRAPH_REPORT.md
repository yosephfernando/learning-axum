# Graph Report - learn-axum  (2026-12-29)

## Corpus Check
- 17 files · ~784 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 1 file(s) not represented in the graph (top: (none) 1)

## Summary
- 52 nodes · 72 edges · 12 communities (4 shown, 8 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Error Handling
- User Listing Query
- User Creation Command
- User Routes
- Router Assembly
- Cargo Manifest
- Queries Module

## God Nodes (most connected - your core abstractions)
1. `AppError` - 13 edges
2. `User` - 7 edges
3. `create_user()` - 6 edges
4. `CreateUserRequest` - 6 edges
5. `CreateUserResponse` - 6 edges
6. `create_user()` - 4 edges
7. `get_all_users()` - 4 edges
8. `all_users()` - 4 edges
9. `create_router()` - 4 edges
10. `NewUser` - 3 edges

## Surprising Connections (you probably didn't know these)
- `create_user()` --references--> `AppError`  [EXTRACTED]
  src/commands/create_user.rs → src/error.rs
- `create_user()` --references--> `AppError`  [EXTRACTED]
  src/handlers/users.rs → src/error.rs
- `create_user()` --references--> `CreateUserRequest`  [EXTRACTED]
  src/handlers/users.rs → src/types/users.rs
- `create_user()` --references--> `CreateUserResponse`  [EXTRACTED]
  src/handlers/users.rs → src/types/users.rs
- `get_all_users()` --references--> `AppError`  [EXTRACTED]
  src/handlers/users.rs → src/error.rs

## Import Cycles
- None detected.

## Communities (12 total, 8 thin omitted)

### Community 0 - "Error Handling"
Cohesion: 0.28
Nodes (5): AppError, BadRequest, Internal, NotFound, ErrorBody

### Community 2 - "User Creation Command"
Cohesion: 0.36
Nodes (4): create_user(), CreateUserRequest, CreateUserResponse, NewUser

### Community 3 - "User Routes"
Cohesion: 0.24
Nodes (3): main(), create_router(), router()

### Community 4 - "Router Assembly"
Cohesion: 0.29
Nodes (5): Architecture, Code graph, Commands, Conventions, Known gaps

## Knowledge Gaps
- **4 isolated node(s):** `learn-axum`, `BadRequest`, `Internal`, `NotFound`
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 24 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppError` connect `Error Handling` to `User Listing Query`, `User Creation Command`, `Queries Module`?**
  _High betweenness centrality (0.140) - this node is a cross-community bridge._
- **What connects `learn-axum`, `BadRequest`, `Internal` to the rest of the system?**
  _4 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Why does `User` connect `Queries Module` to `User Listing Query`, `User Creation Command`?**
  _High betweenness centrality (0.031) - this node is a cross-community bridge._
- **Why does `all_users()` connect `Queries Module` to `Error Handling`?**
  _High betweenness centrality (0.023) - this node is a cross-community bridge._