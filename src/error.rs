use axum::{
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

#[derive(Debug)]
pub enum AppError {
    Rejection(StatusCode, String),
    Duplicate(String),
    NotFound(String),
    Internal(String),
    Validation(String),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            // AppError::BadRequest(message) => {
            //     (StatusCode::BAD_REQUEST, Json(ErrorBody { error: message })).into_response()
            // }
            AppError::Duplicate(message) => {
                (StatusCode::CONFLICT, Json(ErrorBody { error: message })).into_response()
            }

            AppError::NotFound(message) => {
                (StatusCode::NOT_FOUND, Json(ErrorBody { error: message })).into_response()
            }

            AppError::Validation(message) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(ErrorBody { error: message }),
            )
                .into_response(),

            AppError::Internal(message) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorBody { error: message }),
            )
                .into_response(),

            AppError::Rejection(status, message) => {
                (status, Json(ErrorBody { error: message })).into_response()
            }
        }
    }
}

// error.rs: lets `?` convert database errors
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        eprintln!("[database error] {err}");

        match &err {
            sqlx::Error::Database(db_err) => {
                if db_err.is_unique_violation() {
                    AppError::Duplicate("Record already exists".to_string())
                } else {
                    AppError::Internal("Internal server error".to_string())
                }
            }

            sqlx::Error::RowNotFound => AppError::NotFound("Record not found".to_string()),

            _ => AppError::Internal("Internal server error".to_string()),
        }
    }
}

impl From<JsonRejection> for AppError {
    fn from(err: JsonRejection) -> Self {
        AppError::Rejection(err.status(), err.body_text())
    }
}

impl From<PathRejection> for AppError {
    fn from(err: PathRejection) -> Self {
        AppError::Rejection(err.status(), err.body_text())
    }
}

impl From<QueryRejection> for AppError {
    fn from(err: QueryRejection) -> Self {
        AppError::Rejection(err.status(), err.body_text())
    }
}
