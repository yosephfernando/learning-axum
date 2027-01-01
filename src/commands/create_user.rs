use sqlx::PgPool;
use validator::Validate;

use crate::error::AppError;
use crate::types::users::{CreateUserRequest, CreateUserResponse, NewUser, User};

pub async fn create_user(
    db: &PgPool,
    mut req: CreateUserRequest,
) -> Result<CreateUserResponse, AppError> {
    req.data.name = req.data.name.trim().to_string();
    req.data.email = req.data.email.trim().to_lowercase();
    req.data
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let NewUser { name, email } = req.data;

    let user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (name, email)
        VALUES ($1, $2)
        RETURNING id, name, email
        "#,
        name,
        email
    )
    .fetch_one(db)
    .await?;

    Ok(CreateUserResponse {
        data: user,
        message: "User created successfully".to_string(),
    })
}
