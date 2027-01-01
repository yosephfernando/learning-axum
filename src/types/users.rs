use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use validator::Validate;

#[derive(Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
}

#[derive(Deserialize, Validate)]
pub struct NewUser {
    #[validate(length(
        min = 1,
        max = 50,
        message = "Name must be between 1 and 50 characters"
    ))]
    pub name: String,

    #[validate(
        email(message = "Invalid email format"),
        length(
            min = 1,
            max = 100,
            message = "Email must be between 1 and 100 characters"
        )
    )]
    pub email: String,
}

#[derive(Deserialize, Validate)]
pub struct CreateUserRequest {
    #[validate(nested)]
    pub data: NewUser,
}

#[derive(Serialize, Deserialize)]
pub struct CreateUserResponse {
    pub message: String,
    pub data: User,
}

#[derive(Deserialize, Validate)]
#[serde(default)]
pub struct Pagination {
    #[validate(range(min = 1, max = 100, message = "Limit must be between 1 and 100"))]
    pub limit: i64,

    #[validate(range(min = 0, message = "Offset cannot be negative"))]
    pub offset: i64,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            limit: 10,
            offset: 0,
        }
    }
}
