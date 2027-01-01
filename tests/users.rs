use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use learn_axum::{app_state::AppState, routes};
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt; // for `oneshot`

fn app(db: PgPool) -> Router {
    routes::create_router().with_state(AppState { db })
}

async fn get(app: Router, uri: &str) -> (StatusCode, Value) {
    let request = Request::get(uri).body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn post_user(app: Router, name: &str, email: &str) -> (StatusCode, Value) {
    let body = json!({ "data": { "name": name, "email": email } });
    let request = Request::post("/users")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[sqlx::test(migrations = "src/database/migrations")]
async fn create_user_normalizes_input(db: PgPool) {
    let (status, body) = post_user(app(db), " John Doe ", " John@X.com ").await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["name"], "John Doe");
    assert_eq!(body["data"]["email"], "john@x.com");
}

#[sqlx::test(migrations = "src/database/migrations")]
async fn blank_name_is_rejected(db: PgPool) {
    let (status, _) = post_user(app(db), "   ", "john@x.com").await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = "src/database/migrations")]
async fn duplicate_email_returns_409(db: PgPool) {
    let app = app(db);
    post_user(app.clone(), "John", "john@x.com").await;
    let (status, _) = post_user(app, "Johnny", "JOHN@x.com").await;

    assert_eq!(status, StatusCode::CONFLICT);
}

#[sqlx::test(migrations = "src/database/migrations")]
async fn unknown_user_returns_404(db: PgPool) {
    let request = Request::get("/users/999").body(Body::empty()).unwrap();
    let response = app(db).oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

async fn assert_bad_request_with_json_error(app: Router, request: Request<Body>) {
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert!(body["error"].is_string());
}

#[sqlx::test(migrations = "src/database/migrations")]
async fn malformed_json_returns_json_error(db: PgPool) {
    let request = Request::post("/users")
        .header("content-type", "application/json")
        .body(Body::from("{bad"))
        .unwrap();

    assert_bad_request_with_json_error(app(db), request).await;
}

#[sqlx::test(migrations = "src/database/migrations")]
async fn bad_path_id_returns_json_error(db: PgPool) {
    let request = Request::get("/users/abc").body(Body::empty()).unwrap();

    assert_bad_request_with_json_error(app(db), request).await;
}

#[sqlx::test(migrations = "src/database/migrations")]
async fn users_are_paginated(db: PgPool) {
    let app = app(db);
    for name in ["a", "b", "c", "d"] {
        post_user(app.clone(), name, &format!("{name}@x.com")).await;
    }

    let (status, body) = get(app, "/users?limit=2&offset=1").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().unwrap().len(), 2);
    assert_eq!(body[0]["name"], "b");
    assert_eq!(body[1]["name"], "c");
}

#[sqlx::test(migrations = "src/database/migrations")]
async fn bad_pagination_is_rejected(db: PgPool) {
    let app = app(db);

    for uri in ["/users?limit=0", "/users?limit=101", "/users?offset=-1"] {
        let (status, _) = get(app.clone(), uri).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
    }

    let (status, _) = get(app, "/users?limit=abc").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
