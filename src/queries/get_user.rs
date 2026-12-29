use sqlx::PgPool;

use crate::error::AppError;
use crate::types::users::User;

pub async fn all_users(db: &PgPool) -> Result<Vec<User>, AppError> {
    let users = sqlx::query_as::<_, User>("SELECT * FROM users")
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
