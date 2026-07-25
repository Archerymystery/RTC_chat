use crate::error::{Error, Result};
use crate::types::{User, UserIdentifier};
use shared::types::{Algorithm, UserId};
use sqlx::{Error as SqlxError, PgPool, Row, error::ErrorKind};

pub async fn create_user(
    pool: &PgPool,
    username: &str,
    email: &str,
    password_hash: &str,
    public_key: &str,
    algorithm: &Algorithm,
    display_name: &str,
) -> Result<UserId> {
    let query = "INSERT INTO users (username, email, password_hash, public_key, algorithm, display_name) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id";

    let row = sqlx::query(query)
        .bind(username)
        .bind(email)
        .bind(password_hash)
        .bind(public_key)
        .bind(algorithm.as_str())
        .bind(display_name)
        .fetch_one(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::Database(db_err) if db_err.kind() == ErrorKind::UniqueViolation => {
                let msg = db_err.message();
                if msg.contains("username") {
                    Error::UsernameTaken
                } else {
                    Error::EmailTaken
                }
            }
            other => Error::Sqlx(other),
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
                SqlxError::RowNotFound => Error::UserNotFound,
                e => Error::Sqlx(e),
            })?,
        UserIdentifier::Email(email) => sqlx::query("SELECT * FROM users WHERE email = $1")
            .bind(email)
            .fetch_one(pool)
            .await
            .map_err(|e| match e {
                SqlxError::RowNotFound => Error::UserNotFound,
                e => Error::Sqlx(e),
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
