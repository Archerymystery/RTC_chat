use crate::{db::create_pool, email::smtp_init};
use axum::extract::ws::Message;
use lettre::SmtpTransport;
use shared::types::UserId;
use sqlx::PgPool;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{Mutex, mpsc};
use tracing::error;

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

        if let Err(e) = sqlx::migrate!().run(&db).await {
            error!(err = ?e, "Migration failed");
            panic!("Migration failed: {e}");
        }

        let mailer = match smtp_init().await {
            Ok(m) => m,
            Err(e) => {
                error!(err = ?e, "Failed to initialize SMTP");
                panic!("Failed to initialize SMTP: {e}");
            }
        };
        Arc::new(Self {
            db,
            mailer,
            connections: Mutex::new(HashMap::new()),
        })
    }
}
