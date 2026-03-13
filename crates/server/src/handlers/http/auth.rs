use crate::{
    auth::create_token,
    db::{
        email_verification::{can_resend_code, save_verification_code, verify_code},
        user::{create_user, get_user},
    },
    email::send_code,
    state::SharedState,
    types::{GetUserError, RegisterError, ResendCodeStatus, UserIdentifier, VerifyCodeStatus},
};
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use bcrypt::{hash, verify};
use rand::{self, RngExt};
use shared::types::{
    LoginRequest, LoginResponse, RegistrationRequest, RegistrationResponse, ResendRequest,
    ResendResponse, VerifyRequest, VerifyResponse,
};
pub async fn registration_handler(
    State(state): State<SharedState>,
    Json(payload): Json<RegistrationRequest>,
) -> impl IntoResponse {
    match create_user(
        &state.db,
        &payload.username,
        &payload.email,
        &hash(payload.password, 15).unwrap(),
        &payload.public_key,
    )
    .await
    {
        Ok(user_id) => {
            let code: u32 = rand::rng().random_range(100000..=999999);
            let _ = save_verification_code(&state.db, user_id, &code.to_string()).await;
            let _ = send_code(&state.mailer, &payload.email, &code.to_string()).await;
            let response = RegistrationResponse::Success { user_id: user_id };
            (StatusCode::CREATED, Json(response)).into_response()
        }
        Err(RegisterError::UsernameTaken) => (
            StatusCode::CONFLICT,
            Json(RegistrationResponse::Error(
                "Username already taken".to_string(),
            )),
        )
            .into_response(),
        Err(RegisterError::EmailTaken) => (
            StatusCode::CONFLICT,
            Json(RegistrationResponse::Error(
                "Email already taken".to_string(),
            )),
        )
            .into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
pub async fn verify_handler(
    State(state): State<SharedState>,
    Json(payload): Json<VerifyRequest>,
) -> impl IntoResponse {
    match verify_code(&state.db, payload.user_id, &payload.code).await {
        Ok(VerifyCodeStatus::Success) => (StatusCode::OK, Json(VerifyResponse::Success)),
        Ok(VerifyCodeStatus::InvalidCode) => (StatusCode::OK, Json(VerifyResponse::InvalidCode)),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(VerifyResponse::Error("INTERNAL_SERVER_ERROR".to_owned())),
        ),
    }
}
pub async fn resend_handler(
    State(state): State<SharedState>,
    Json(payload): Json<ResendRequest>,
) -> impl IntoResponse {
    println!("test");
    let status = can_resend_code(&state.db, payload.user_id).await;
    match status {
        Ok(ResendCodeStatus::Allowed) => {
            let user = match get_user(&state.db, UserIdentifier::Id(payload.user_id)).await {
                Ok(u) => u,
                Err(GetUserError::NotFound) => {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(ResendResponse::Error("Invalid user id".to_owned())),
                    );
                }
                Err(_) => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(ResendResponse::Error("INTERNAL_SERVER_ERROR".to_owned())),
                    );
                }
            };
            let code: u32 = rand::rng().random_range(100000..=999999);
            let _ = save_verification_code(&state.db, payload.user_id, &code.to_string()).await;
            let _ = send_code(&state.mailer, &user.email, &code.to_string()).await;
            (StatusCode::OK, Json(ResendResponse::Success))
        }
        Ok(ResendCodeStatus::AlreadyVerified) => (
            StatusCode::BAD_REQUEST,
            Json(ResendResponse::Error("User is verified".to_owned())),
        ),
        Ok(ResendCodeStatus::TooSoon { seconds_remaining }) => (
            StatusCode::BAD_REQUEST,
            Json(ResendResponse::Error(format!(
                "Wait {} seconds",
                seconds_remaining
            ))),
        ),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ResendResponse::Error("INTERNAL_SERVER_ERROR".to_owned())),
        ),
    }
}

pub async fn login_handler(
    State(state): State<SharedState>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {
    let user = match get_user(&state.db, UserIdentifier::Email(payload.email)).await {
        Ok(user) => user,
        Err(GetUserError::NotFound) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(LoginResponse::Error("Invalid email or password".to_owned())),
            );
        }
        Err(GetUserError::DbError(e)) => {
            eprintln!("Error in login_handler: {e:?}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(LoginResponse::Error("INTERNAL_SERVER_ERROR".to_owned())),
            );
        }
    };
    match verify(&payload.password, &user.password_hash) {
        Ok(is_valid) => match is_valid {
            true => {
                return (
                    StatusCode::OK,
                    Json(LoginResponse::Success {
                        jwt: create_token(user.id),
                    }),
                );
            }
            false => {
                return (
                    StatusCode::UNAUTHORIZED,
                    Json(LoginResponse::Error("Invalid email or password".to_owned())),
                );
            }
        },
        Err(e) => {
            eprintln!("Error in login_handler: {e:?}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(LoginResponse::Error("INTERNAL_SERVER_ERROR".to_owned())),
            );
        }
    };
}
