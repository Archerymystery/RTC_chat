pub mod auth;

use axum::{http::StatusCode, response::IntoResponse};

pub async fn http_handler() -> impl IntoResponse {
    (StatusCode::OK, "Hello from HTTP!")
}
