use crate::{
    auth::create_token,
    db::{
        email_verification::{can_resend_code, save_verification_code, verify_code},
        user::{create_user, get_user},
    },
    email::send_code,
    error::Error,
    state::SharedState,
    types::{ResendCodeStatus, UserIdentifier, VerifyCodeStatus},
};
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use bcrypt::{hash, verify};
use rand::{self, RngExt};
use shared::{
    types::{
        LoginRequest, LoginResponse, RegistrationFieldError, RegistrationRequest,
        RegistrationResponse, ResendRequest, ResendResponse, VerifyRequest, VerifyResponse,
    },
    utils::{
        is_email, validate_display_name, validate_password, validate_pub_key, validate_username,
    },
};
use tracing::{error, warn};

pub async fn registration_handler(
    State(state): State<SharedState>,
    Json(payload): Json<RegistrationRequest>,
) -> impl IntoResponse {
    let mut validation_errors: Vec<RegistrationFieldError> = vec![];
    if !is_email(&payload.email) {
        validation_errors.push(RegistrationFieldError::InvalidEmail);
    }
    if let Err(errors) = validate_password(&payload.password) {
        validation_errors.push(RegistrationFieldError::InvalidPassword { errors });
    }
    if let Err(errors) = validate_username(&payload.username) {
        validation_errors.push(RegistrationFieldError::InvalidUsername { errors });
    }
    if let Err(errors) = validate_display_name(&payload.display_name) {
        validation_errors.push(RegistrationFieldError::InvalidDisplayName { errors });
    }
    if let Err(error) = validate_pub_key(&payload.public_key, &payload.algorithm) {
        validation_errors.push(RegistrationFieldError::InvalidKey { error });
    }
    if !validation_errors.is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(RegistrationResponse::ValidationFailed {
                errors: validation_errors,
            }),
        );
    }
    let password_hash = match hash(payload.password, 15) {
        Ok(h) => h,
        Err(e) => {
            error!(err = ?e, "Failed to hash password");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(RegistrationResponse::InternalServerError),
            );
        }
    };

    match create_user(
        &state.db,
        &payload.username,
        &payload.email,
        &password_hash,
        &payload.public_key,
        &payload.algorithm,
        &payload.display_name,
    )
    .await
    {
        Ok(user_id) => {
            let code: u32 = rand::rng().random_range(100000..=999999);
            if let Err(e) = save_verification_code(&state.db, user_id, &code.to_string()).await {
                error!(err = ?e, user_id = user_id.0, "Failed to save verification code");
            }
            if let Err(e) = send_code(&state.mailer, &payload.email, &code.to_string()).await {
                warn!(err = ?e, email = &payload.email, "Failed to send verification email");
            }
            (
                StatusCode::CREATED,
                Json(RegistrationResponse::Success { user_id }),
            )
        }
        Err(Error::UsernameTaken) => (
            StatusCode::CONFLICT,
            Json(RegistrationResponse::UsernameTaken),
        ),
        Err(Error::EmailTaken) => (StatusCode::CONFLICT, Json(RegistrationResponse::EmailTaken)),

        Err(e) => {
            error!(err = ?e, "registration_handler create_user failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(RegistrationResponse::InternalServerError),
            )
        }
    }
}

pub async fn verify_handler(
    State(state): State<SharedState>,
    Json(payload): Json<VerifyRequest>,
) -> impl IntoResponse {
    match verify_code(&state.db, payload.user_id, &payload.code).await {
        Ok(VerifyCodeStatus::Success) => (StatusCode::OK, Json(VerifyResponse::Success)),
        Ok(VerifyCodeStatus::InvalidCode) => (StatusCode::OK, Json(VerifyResponse::InvalidCode)),
        Err(e) => {
            error!(err = ?e, user_id = payload.user_id.0, "verify_handler failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(VerifyResponse::InternalServerError),
            )
        }
    }
}

pub async fn resend_handler(
    State(state): State<SharedState>,
    Json(payload): Json<ResendRequest>,
) -> impl IntoResponse {
    match can_resend_code(&state.db, payload.user_id).await {
        Ok(ResendCodeStatus::Allowed) => {
            let user = match get_user(&state.db, UserIdentifier::Id(payload.user_id)).await {
                Ok(u) => u,
                Err(Error::UserNotFound) => {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(ResendResponse::InternalServerError),
                    );
                }
                Err(e) => {
                    error!(err = ?e, user_id = payload.user_id.0, "resend_handler get_user failed");
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(ResendResponse::InternalServerError),
                    );
                }
            };
            let code: u32 = rand::rng().random_range(100000..=999999);
            if let Err(e) =
                save_verification_code(&state.db, payload.user_id, &code.to_string()).await
            {
                error!(err = ?e, user_id = payload.user_id.0, "resend_handler save_verification_code failed");
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ResendResponse::InternalServerError),
                );
            }
            if let Err(e) = send_code(&state.mailer, &user.email, &code.to_string()).await {
                warn!(err = ?e, email = &user.email, "resend_handler send_code failed");
            }
            (StatusCode::OK, Json(ResendResponse::Success))
        }
        Ok(ResendCodeStatus::AlreadyVerified) => (
            StatusCode::BAD_REQUEST,
            Json(ResendResponse::AlreadyVerified),
        ),
        Ok(ResendCodeStatus::TooSoon { seconds_remaining }) => (
            StatusCode::BAD_REQUEST,
            Json(ResendResponse::TooSoon {
                seconds: seconds_remaining,
            }),
        ),
        Err(e) => {
            error!(err = ?e, user_id = payload.user_id.0, "resend_handler can_resend_code failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ResendResponse::InternalServerError),
            )
        }
    }
}

pub async fn login_handler(
    State(state): State<SharedState>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {
    let user = match get_user(&state.db, UserIdentifier::Email(payload.email.clone())).await {
        Ok(user) => user,
        Err(Error::UserNotFound) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(LoginResponse::InvalidCredentials),
            );
        }
        Err(e) => {
            error!(err = ?e, email = &payload.email, "login_handler get_user failed");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(LoginResponse::InternalServerError),
            );
        }
    };

    match verify(&payload.password, &user.password_hash) {
        Ok(true) => (
            StatusCode::OK,
            Json(LoginResponse::Success {
                jwt: create_token(user.id),
            }),
        ),
        Ok(false) => (
            StatusCode::UNAUTHORIZED,
            Json(LoginResponse::InvalidCredentials),
        ),
        Err(e) => {
            error!(err = ?e, "login_handler bcrypt verify failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(LoginResponse::InternalServerError),
            )
        }
    }
}
