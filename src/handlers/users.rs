use crate::commands;
use crate::error::AppError;
use crate::queries;
use crate::types::users::{CreateUserRequest, CreateUserResponse, Pagination, User};
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use sqlx::PgPool;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};

pub async fn create_user(
    State(db): State<PgPool>,
    payload: Result<Json<CreateUserRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<CreateUserResponse>), AppError> {
    let Json(payload) = payload?;
    let result = commands::create_user(&db, payload).await?;
    Ok((StatusCode::CREATED, Json(result)))
}
pub async fn get_all_users(
    State(db): State<PgPool>,
    page: Result<Query<Pagination>, QueryRejection>,
) -> Result<Json<Vec<User>>, AppError> {
    let Query(page) = page?;
    let result = queries::all_users(&db, page).await?;
    Ok(Json(result))
}
pub async fn get_user_by_id(
    State(db): State<PgPool>,
    user_id: Result<Path<i32>, PathRejection>,
) -> Result<Json<User>, AppError> {
    let Path(user_id) = user_id?;
    let result = queries::user_by_id(&db, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
    Ok(Json(result))
}
