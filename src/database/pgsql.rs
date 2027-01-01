//! Shared by every example: one way to get a pool.
use sqlx::postgres::{PgPool, PgPoolOptions};

/// Connect using `DATABASE_URL`, with a small pool: the examples never need more.
pub async fn connect() -> Result<PgPool, sqlx::Error> {
    let url = std::env::var("DATABASE_URL").expect("set DATABASE_URL (see the setup chapter)");
    PgPoolOptions::new().max_connections(5).connect(&url).await
}
