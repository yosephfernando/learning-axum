use crate::error::AppError;
use crate::types::users::{CreateUserRequest, CreateUserResponse, NewUser, User};

pub async fn create_user(req: CreateUserRequest) -> Result<CreateUserResponse, AppError> {
    let NewUser { name, email } = req.data;
    let name = name.trim().to_string();
    let email = email.trim().to_string();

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

    let id = rand::random::<u32>();
    // Simulate user creation logic (e.g., saving to a database)
    let user = User { id, email, name };
    Ok(CreateUserResponse {
        data: user,
        message: "User created successfully".to_string(),
    })
}
