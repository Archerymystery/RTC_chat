use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use shared::types::UserId;
use std::env;

#[derive(Serialize, Deserialize, Debug)]
pub struct Claims {
    pub sub: UserId,
    pub exp: usize,
}

pub fn create_token(user_id: UserId) -> String {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET not set");

    let claims = Claims {
        sub: user_id,
        exp: chrono::Utc::now().timestamp() as usize + 60 * 60 * 24 * 30,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .unwrap()
}

pub fn validate_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET not set");

    let decoded = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;

    Ok(decoded.claims)
}
