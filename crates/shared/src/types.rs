use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UserId(pub i64);

#[derive(Deserialize, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Private { to_id: UserId, message: String },
}

#[derive(Serialize, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Private { from_id: UserId, message: String },
    Error { reason: String },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrationRequest {
    pub email: String,
    pub password: String,
    pub public_key: String,
    pub username: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RegistrationResponse {
    Success { user_id: UserId },
    UsernameTaken,
    EmailTaken,
    InvalidEmail,
    InvalidPassword,
    InternalServerError,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyRequest {
    pub user_id: UserId,
    pub code: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VerifyResponse {
    Success,
    InvalidCode,
    InvalidId,
    InternalServerError,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResendRequest {
    pub user_id: UserId,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResendResponse {
    Success,
    AlreadyVerified,
    TooSoon { seconds: i64 },
    InternalServerError,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoginResponse {
    Success { jwt: String },
    InvalidCredentials,
    InternalServerError,
}
