mod commands;
mod error;
mod handlers;
mod queries;
mod routes;
mod types;

use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app = routes::create_router();

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
