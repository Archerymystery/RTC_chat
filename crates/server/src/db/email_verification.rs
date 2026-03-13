use crate::error::{Error, Result};
use crate::types::{ResendCodeStatus, VerifyCodeStatus};
use chrono::{DateTime, Duration, Utc};
use shared::types::UserId;
use sqlx::{PgPool, Row};
use tracing::{error, warn};

pub async fn save_verification_code(pool: &PgPool, user_id: UserId, code: &str) -> Result<()> {
    let query = "INSERT INTO email_verifications (user_id, code, expires_at) VALUES ($1, $2, $3)";
    let expires_at = Utc::now() + Duration::minutes(15);
    sqlx::query(query)
        .bind(user_id.0)
        .bind(code)
        .bind(expires_at)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn verify_code(pool: &PgPool, user_id: UserId, code: &str) -> Result<VerifyCodeStatus> {
    let query = "SELECT id, code, expires_at FROM email_verifications WHERE user_id = $1;";
    let rows = sqlx::query(query).bind(user_id.0).fetch_all(pool).await?;

    for row in rows {
        let id: i64 = row.get("id");
        let expires_at: DateTime<Utc> = row.get("expires_at");

        if Utc::now() >= expires_at {
            if let Err(e) = sqlx::query("DELETE FROM email_verifications WHERE id = $1;")
                .bind(id)
                .execute(pool)
                .await
            {
                warn!(err = ?e, id, "Failed to delete expired verification code");
            }
            continue;
        }

        let code_db: String = row.get("code");
        if code_db == code {
            if let Err(e) = sqlx::query("UPDATE users SET is_verified = TRUE WHERE id = $1;")
                .bind(user_id.0)
                .execute(pool)
                .await
            {
                error!(err = ?e, user_id = user_id.0, "Failed to update is_verified");
                return Err(Error::Sqlx(e));
            }

            if let Err(e) = sqlx::query("DELETE FROM email_verifications WHERE id = $1;")
                .bind(id)
                .execute(pool)
                .await
            {
                warn!(err = ?e, id, "Failed to delete verification code after success");
            }

            return Ok(VerifyCodeStatus::Success);
        }
    }

    Ok(VerifyCodeStatus::InvalidCode)
}

pub async fn can_resend_code(pool: &PgPool, user_id: UserId) -> Result<ResendCodeStatus> {
    let query = "SELECT is_verified FROM users WHERE id = $1";
    let row = sqlx::query(query)
        .bind(user_id.0)
        .fetch_one(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => Error::UserNotFound,
            e => Error::Sqlx(e),
        })?;

    let is_verified: bool = row.get("is_verified");
    if is_verified {
        return Ok(ResendCodeStatus::AlreadyVerified);
    }

    let query = "SELECT created_at FROM email_verifications WHERE user_id = $1";
    let rows = sqlx::query(query).bind(user_id.0).fetch_all(pool).await?;

    for row in rows {
        let created_at: DateTime<Utc> = row.get("created_at");
        let diff = Utc::now() - created_at;
        if diff.num_seconds() < 60 {
            return Ok(ResendCodeStatus::TooSoon {
                seconds_remaining: 60 - diff.num_seconds(),
            });
        }
    }

    Ok(ResendCodeStatus::Allowed)
}
