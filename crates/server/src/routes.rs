use crate::{
    handlers::{
        http::{http_handler, login_handler, registration_handler},
        ws::ws_handler,
    },
    state::SharedState,
};
use axum::{
    Router,
    routing::{get, post},
};

pub fn create_router(state: SharedState) -> Router {
    Router::new()
        .route("/", get(http_handler))
        .route("/auth/registration", post(registration_handler))
        .route("/auth/login", post(login_handler))
        .route("/ws", get(ws_handler))
        .with_state(state)
}
