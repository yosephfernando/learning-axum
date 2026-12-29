use crate::app_state::AppState;
use crate::commands;
use crate::error::AppError;
use crate::queries;
use crate::types::users::{CreateUserRequest, CreateUserResponse, User};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<CreateUserResponse>), AppError> {
    let result = commands::create_user(&state.db, payload).await?;
    println!("[create_user] success: id={}", result.data.id);
    Ok((StatusCode::CREATED, Json(result)))
}
pub async fn get_all_users(State(state): State<AppState>) -> Result<Json<Vec<User>>, AppError> {
    let result = queries::all_users(&state.db).await?;
    Ok(Json(result))
}
pub async fn get_user_by_id(
    State(state): State<AppState>,
    Path(user_id): Path<i32>,
) -> Result<Json<User>, AppError> {
    let result = queries::user_by_id(&state.db, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
    Ok(Json(result))
}
