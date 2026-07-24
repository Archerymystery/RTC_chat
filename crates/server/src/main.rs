mod auth;
mod db;
mod email;
mod error;
mod handlers;
mod routes;
mod state;
mod types;
mod utils;
use state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .unwrap();
    dotenvy::dotenv().ok();
    let shared_state = AppState::new().await;
    let app = routes::create_router(shared_state);
    let addr = "127.0.0.1:8080";
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("Server started on http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}
