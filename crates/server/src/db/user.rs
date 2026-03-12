use crate::types::{RegisterError, User, UserIdentifier};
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
pub async fn get_user(pool: &PgPool, identifier: UserIdentifier) -> Result<User> {
    let row = match identifier {
        UserIdentifier::Id(id) => sqlx::query("SELECT * FROM users WHERE id = $1")
            .bind(id.0)
            .fetch_one(pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => anyhow::anyhow!("User not found"),
                _ => anyhow::anyhow!("Database error: {e}"),
            })?,
        UserIdentifier::Email(email) => sqlx::query("SELECT * FROM users WHERE email = $1")
            .bind(email)
            .fetch_one(pool)
            .await
            .map_err(|e| match e {
                sqlx::Error::RowNotFound => anyhow::anyhow!("User not found"),
                _ => anyhow::anyhow!("Database error: {e}"),
            })?,
    };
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
