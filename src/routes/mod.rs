mod users;

use crate::app_state::AppState;
use axum::Router;
use tower_http::trace::TraceLayer;

pub fn create_router() -> Router<AppState> {
    Router::new()
        .nest("/users", users::router())
        .layer(TraceLayer::new_for_http())
}
