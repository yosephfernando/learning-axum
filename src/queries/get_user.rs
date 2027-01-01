use crate::error::AppError;
use crate::types::users::{Pagination, User};
use sqlx::PgPool;
use validator::Validate;

pub async fn all_users(db: &PgPool, page: Pagination) -> Result<Vec<User>, AppError> {
    page.validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let users = sqlx::query_as::<_, User>("SELECT * FROM users ORDER BY id LIMIT $1 OFFSET $2")
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(db)
        .await?;
    Ok(users)
}

pub async fn user_by_id(db: &PgPool, user_id: i32) -> Result<Option<User>, AppError> {
    let user_by_id = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(db)
        .await?;
    Ok(user_by_id)
}
