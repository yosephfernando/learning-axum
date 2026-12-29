use crate::error::AppError;
use crate::types::users::User;

pub async fn all_users() -> Result<Vec<User>, AppError> {
    Ok(vec![
        User {
            id: 1,
            name: "John Doe".to_string(),
            email: "john.doe@example.com".to_string(),
        },
        User {
            id: 2,
            name: "Jane Smith".to_string(),
            email: "jane.smith@example.com".to_string(),
        },
    ])
}
