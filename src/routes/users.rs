use axum::{routing::get, Router};

use crate::handlers::users;

pub fn router() -> Router {
    Router::new().route("/", get(users::get_all_users).post(users::create_user))
}
