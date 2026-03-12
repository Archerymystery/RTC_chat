use crate::{
    handlers::{
        http::{
            auth::{login_handler, registration_handler, resend_handler, verify_handler},
            http_handler,
        },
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
        .route("/auth/verify", post(verify_handler))
        .route("/auth/resend", post(resend_handler))
        .route("/ws", get(ws_handler))
        .with_state(state)
}
