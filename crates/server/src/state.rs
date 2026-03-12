use crate::{db::create_pool, email::smtp_init};
use axum::extract::ws::Message;
use lettre::SmtpTransport;
use shared::types::UserId;
use sqlx::PgPool;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{Mutex, mpsc};
pub type Tx = mpsc::UnboundedSender<Message>;
pub type SharedState = Arc<AppState>;

pub struct AppState {
    pub db: PgPool,
    pub mailer: SmtpTransport,
    pub connections: Mutex<HashMap<UserId, Tx>>,
}

impl AppState {
    pub async fn new() -> SharedState {
        let db = create_pool().await;
        sqlx::migrate!().run(&db).await.expect("Migration failed");
        let mailer = smtp_init().await.unwrap();
        Arc::new(Self {
            db,
            mailer,
            connections: Mutex::new(HashMap::new()),
        })
    }
}
