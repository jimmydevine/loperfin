use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use rand::Rng;
use serde::Deserialize;

use crate::auth::{email, password, token};
use crate::db::users;
use crate::errors::AppError;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

#[derive(Deserialize)]
pub struct ResetPasswordRequest {
    pub email: String,
    pub reset_token: String,
    pub new_password: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let email_trimmed = req.email.trim().to_lowercase();
    let name_trimmed = req.name.trim().to_string();

    if email_trimmed.is_empty() || !email_trimmed.contains('@') {
        return Err(AppError::BadRequest("Invalid email address".to_string()));
    }
    if req.password.len() < 8 {
        return Err(AppError::BadRequest(
            "Password must be at least 8 characters".to_string(),
        ));
    }
    if name_trimmed.is_empty() {
        return Err(AppError::BadRequest("Name is required".to_string()));
    }

    let existing = users::find_by_email(&state.db, &email_trimmed).await?;
    if existing.is_some() {
        return Err(AppError::Conflict(
            "An account with this email already exists".to_string(),
        ));
    }

    let password_hash = password::hash_password(&req.password)?;
    let id = uuid::Uuid::new_v4().to_string();

    users::create(&state.db, &id, &email_trimmed, &password_hash, &name_trimmed).await?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "message": "User created successfully",
            "user": {
                "id": id,
                "email": email_trimmed,
                "name": name_trimmed,
            }
        })),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let email_trimmed = req.email.trim().to_lowercase();

    if email_trimmed.is_empty() {
        return Err(AppError::BadRequest("Email is required".to_string()));
    }
    if req.password.is_empty() {
        return Err(AppError::BadRequest("Password is required".to_string()));
    }

    let user = users::find_by_email(&state.db, &email_trimmed)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password".to_string()))?;

    let valid = password::verify_password(&req.password, &user.password_hash)?;
    if !valid {
        return Err(AppError::Unauthorized(
            "Invalid email or password".to_string(),
        ));
    }

    let jwt = token::create_token(
        &user.id,
        &user.email,
        &state.config.auth.jwt_secret,
        state.config.auth.jwt_expiration_hours,
    )?;

    Ok(Json(serde_json::json!({
        "token": jwt,
        "user": {
            "id": user.id,
            "email": user.email,
            "name": user.name,
        }
    })))
}

pub async fn forgot_password(
    State(state): State<AppState>,
    Json(req): Json<ForgotPasswordRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let email_trimmed = req.email.trim().to_lowercase();

    // Always return success to prevent email enumeration
    let response = serde_json::json!({
        "message": "If an account with that email exists, a reset email has been sent."
    });

    let user = users::find_by_email(&state.db, &email_trimmed).await?;
    if user.is_none() {
        return Ok(Json(response));
    }

    // Generate a random 64-char hex token
    let reset_token = {
        let mut rng = rand::thread_rng();
        let token_bytes: Vec<u8> = (0..32).map(|_| rng.gen::<u8>()).collect();
        hex::encode(&token_bytes)
    };

    let expiry = chrono::Utc::now().naive_utc() + chrono::Duration::hours(1);

    users::set_reset_token(&state.db, &email_trimmed, &reset_token, expiry).await?;

    let reset_link = format!(
        "http://{}:{}/forgot-password?token={}&email={}",
        state.config.server.host, state.config.server.port, reset_token, email_trimmed
    );

    if let Err(e) = email::send_reset_email(&state.config.smtp, &email_trimmed, &reset_link).await
    {
        tracing::error!("Failed to send reset email to {}: {}", email_trimmed, e);
        // Still return success to avoid leaking info
    }

    Ok(Json(response))
}

pub async fn reset_password(
    State(state): State<AppState>,
    Json(req): Json<ResetPasswordRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let email_trimmed = req.email.trim().to_lowercase();

    if req.new_password.len() < 8 {
        return Err(AppError::BadRequest(
            "Password must be at least 8 characters".to_string(),
        ));
    }
    if req.reset_token.is_empty() {
        return Err(AppError::BadRequest("Reset token is required".to_string()));
    }

    let new_hash = password::hash_password(&req.new_password)?;

    let updated =
        users::reset_password(&state.db, &email_trimmed, &req.reset_token, &new_hash).await?;

    if !updated {
        return Err(AppError::Unauthorized(
            "Invalid or expired reset token".to_string(),
        ));
    }

    Ok(Json(serde_json::json!({
        "message": "Password reset successfully"
    })))
}
