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
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Algorithm {
    #[serde(rename = "RSA-1024")]
    Rsa1024,
    #[serde(rename = "RSA-2048")]
    Rsa2048,
    #[serde(rename = "RSA-4096")]
    Rsa4096,
}
impl Algorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            Algorithm::Rsa1024 => "RSA-1024",
            Algorithm::Rsa2048 => "RSA-2048",
            Algorithm::Rsa4096 => "RSA-4096",
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrationRequest {
    pub email: String,
    pub password: String,
    pub public_key: String,
    pub algorithm: Algorithm,
    pub username: String,
    pub display_name: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum PasswordError {
    TooShort { min: usize, actual: usize },
    MissingUppercase,
    MissingLowercase,
    MissingDigit,
    MissingSpecialChar,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum UsernameError {
    TooShort { min: usize, actual: usize },
    TooLong { max: usize, actual: usize },
    ProhibitedCharacters { chars: Vec<char> },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum DisplayNameError {
    TooShort { min: usize, actual: usize },
    TooLong { max: usize, actual: usize },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum KeyError {
    InvalidPem,
    WrongKeySize { expected: usize, actual: usize },
    UnsupportedForAlgorithm,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum RegistrationFieldError {
    InvalidEmail,
    InvalidPassword { errors: Vec<PasswordError> },
    InvalidUsername { errors: Vec<UsernameError> },
    InvalidDisplayName { errors: Vec<DisplayNameError> },
    InvalidKey { error: KeyError },
}

#[derive(Debug, Clone, Serialize)]
pub enum RegistrationResponse {
    Success { user_id: UserId },
    UsernameTaken,
    EmailTaken,
    ValidationFailed { errors: Vec<RegistrationFieldError> },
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
