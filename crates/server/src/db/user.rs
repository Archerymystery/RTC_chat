use crate::types::{RegisterError, User};
use anyhow::Result;
use shared::types::UserId;
use sqlx::{PgPool, Row, error::ErrorKind};

pub async fn create_user(
    pool: &PgPool,
    username: &str,
    email: &str,
    password_hash: &str,
    public_key: &str,
) -> Result<UserId, RegisterError> {
    let query = "INSERT INTO users (username, email, password_hash, public_key) VALUES ($1, $2, $3, $4) RETURNING id";

    let row = sqlx::query(query)
        .bind(&username)
        .bind(&email)
        .bind(&password_hash)
        .bind(&public_key)
        .fetch_one(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(db_err) if db_err.kind() == ErrorKind::UniqueViolation => {
                let msg = db_err.message();
                if msg.contains("username") {
                    RegisterError::UsernameTaken
                } else {
                    RegisterError::EmailTaken
                }
            }
            other => RegisterError::DbError(other),
        })?;

    let id: i64 = row.get("id");
    Ok(UserId(id))
}
pub async fn get_user(pool: &PgPool, user_id: UserId) -> Result<User> {
    let query = "SELECT * FROM users WHERE id = $1";
    let row = sqlx::query(query)
        .bind(user_id.0 as i64)
        .fetch_one(pool)
        .await?;
    Ok(User {
        id: UserId(row.get("id")),
        username: row.get("username"),
        email: row.get("email"),
        password_hash: row.get("password_hash"),
        public_key: row.get("public_key"),
        is_verified: row.get("is_verified"),
        created_at: row.get("created_at"),
    })
}
