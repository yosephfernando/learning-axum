use crate::commands;
use crate::error::AppError;
use crate::queries;
use crate::types::users::{CreateUserRequest, CreateUserResponse, User};

use axum::{http::StatusCode, Json};

pub async fn create_user(
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<CreateUserResponse>), AppError> {
    let result = commands::create_user(payload).await?;
    println!("[create_user] success: id={}", result.data.id);
    Ok((StatusCode::CREATED, Json(result)))
}
pub async fn get_all_users() -> Result<Json<Vec<User>>, AppError> {
    let result = queries::all_users().await?;
    Ok(Json(result))
}
