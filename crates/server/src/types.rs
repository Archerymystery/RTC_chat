use chrono::{DateTime, Utc};
use shared::types::UserId;

#[derive(Debug)]
pub enum RegisterError {
    UsernameTaken,
    EmailTaken,
    DbError(sqlx::Error),
}
#[derive(Debug)]
pub enum ResendCodeStatus {
    Allowed,
    AlreadyVerified,
    TooSoon { seconds_remaining: i64 },
}
#[derive(Debug)]
#[allow(dead_code)]
pub struct User {
    pub id: UserId,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub public_key: String,
    pub is_verified: bool,
    pub created_at: DateTime<Utc>,
}
#[derive(Debug)]
pub enum VerifyCodeStatus {
    Success,
    InvalidCode,
}
pub enum UserIdentifier {
    Id(UserId),
    Email(String),
}
#[derive(Debug)]
pub enum GetUserError {
    NotFound,
    DbError(sqlx::Error),
}
