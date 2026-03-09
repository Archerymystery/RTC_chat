use crate::state::SharedState;
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde::{Deserialize, Serialize};
#[derive(Deserialize)]
pub struct CreatePostRequest {
    pub title: String,
    pub body: String,
}

#[derive(Serialize)]
pub struct CreatePostResponse {
    pub id: u64,
    pub title: String,
}

pub async fn http_handler() -> impl IntoResponse {
    (StatusCode::OK, "Hello from HTTP!")
}
pub async fn registration_handler(
    State(state): State<SharedState>,
    Json(payload): Json<CreatePostRequest>,
) -> impl IntoResponse {
    println!("Title: {}", payload.title);
    println!("Body: {}", payload.body);

    let response = CreatePostResponse {
        id: 1,
        title: payload.title,
    };

    (StatusCode::CREATED, Json(response))
}
pub async fn login_handler() -> impl IntoResponse {
    (StatusCode::OK, "Hello from HTTP!")
}
