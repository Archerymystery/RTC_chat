use axum::extract::ws::Message;
use shared::types::UserId;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{Mutex, mpsc};
pub type Tx = mpsc::UnboundedSender<Message>;
pub type SharedState = Arc<AppState>;

pub struct AppState {
    pub connections: Mutex<HashMap<UserId, Tx>>,
}

impl AppState {
    pub fn new() -> SharedState {
        Arc::new(Self {
            connections: Mutex::new(HashMap::new()),
        })
    }
}
