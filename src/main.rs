mod app_state;
mod commands;
mod database;
mod error;
mod handlers;
mod queries;
mod routes;
mod types;

use app_state::AppState;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db = database::mysql::connect()
        .await
        .expect("failed to connect to the database");
    let app = routes::create_router().with_state(AppState { db });

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
