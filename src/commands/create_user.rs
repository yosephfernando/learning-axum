use sqlx::PgPool;

use crate::error::AppError;
use crate::types::users::{CreateUserRequest, CreateUserResponse, NewUser, User};

pub async fn create_user(
    db: &PgPool,
    req: CreateUserRequest,
) -> Result<CreateUserResponse, AppError> {
    let NewUser { name, email } = req.data;
    let name = name.trim().to_lowercase().to_string();
    let email = email.trim().to_lowercase().to_string();

    if name.is_empty() {
        return Err(AppError::BadRequest("Name cannot be empty".to_string()));
    }
    if email.is_empty() {
        return Err(AppError::BadRequest("Email cannot be empty".to_string()));
    }

    // validate email input
    let regex = regex::Regex::new(r"^[\w\.-]+@[\w\.-]+\.\w+$").unwrap();
    if !regex.is_match(&email) {
        return Err(AppError::BadRequest("Invalid email format".to_string()));
    }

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
    .await
    .map_err(|e| {
        eprintln!("[create_user] database error: {}", e);

        match &e {
            sqlx::Error::Database(db_err) => {
                if db_err.is_unique_violation() {
                    AppError::Duplicate("Email already exists".to_string())
                } else {
                    AppError::Internal("Failed to create user".to_string())
                }
            }
            _ => AppError::Internal("Failed to create user".to_string()),
        }
    })?;

    Ok(CreateUserResponse {
        data: user,
        message: "User created successfully".to_string(),
    })
}
