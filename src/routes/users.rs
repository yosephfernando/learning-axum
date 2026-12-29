use axum::{routing::get, Router};

use crate::app_state::AppState;
use crate::handlers::users;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(users::get_all_users).post(users::create_user))
        .route("/{user_id}", get(users::get_user_by_id))
}
