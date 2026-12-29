mod users;

use crate::app_state::AppState;
use axum::Router;
pub fn create_router() -> Router<AppState> {
    Router::new().nest("/users", users::router())
}
