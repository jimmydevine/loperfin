use axum::extract::State;
use axum::Json;
use serde::Deserialize;

use crate::auth::extractor::AuthUser;
use crate::auth::password;
use crate::db::users;
use crate::errors::AppError;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct UpdateProfileRequest {
    pub name: String,
    pub email: String,
    pub theme: Option<String>,
}

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

pub async fn get_profile(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let user = users::find_by_id(&state.db, &claims.sub)
        .await?
        .ok_or_else(|| AppError::Unauthorized("User not found".to_string()))?;

    Ok(Json(serde_json::json!({
        "user": {
            "id": user.id,
            "email": user.email,
            "name": user.name,
            "theme": user.theme,
        }
    })))
}

pub async fn update_profile(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<UpdateProfileRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let name_trimmed = req.name.trim().to_string();
    let email_trimmed = req.email.trim().to_lowercase();

    if name_trimmed.is_empty() {
        return Err(AppError::BadRequest("Name is required".to_string()));
    }
    if email_trimmed.is_empty() || !email_trimmed.contains('@') {
        return Err(AppError::BadRequest("Invalid email address".to_string()));
    }

    // Check if email is taken by another user
    if let Some(existing) = users::find_by_email(&state.db, &email_trimmed).await? {
        if existing.id != claims.sub {
            return Err(AppError::Conflict(
                "An account with this email already exists".to_string(),
            ));
        }
    }

    users::update_profile(&state.db, &claims.sub, &name_trimmed, &email_trimmed).await?;

    let theme = if let Some(ref t) = req.theme {
        let t = t.trim().to_lowercase();
        if t != "light" && t != "dark" {
            return Err(AppError::BadRequest("Theme must be 'light' or 'dark'".to_string()));
        }
        users::update_theme(&state.db, &claims.sub, &t).await?;
        t
    } else {
        "light".to_string()
    };

    Ok(Json(serde_json::json!({
        "message": "Profile updated successfully",
        "user": {
            "id": claims.sub,
            "email": email_trimmed,
            "name": name_trimmed,
            "theme": theme,
        }
    })))
}

pub async fn change_password(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if req.new_password.len() < 8 {
        return Err(AppError::BadRequest(
            "New password must be at least 8 characters".to_string(),
        ));
    }

    let user = users::find_by_id(&state.db, &claims.sub)
        .await?
        .ok_or_else(|| AppError::Unauthorized("User not found".to_string()))?;

    let valid = password::verify_password(&req.current_password, &user.password_hash)?;
    if !valid {
        return Err(AppError::Unauthorized(
            "Current password is incorrect".to_string(),
        ));
    }

    let new_hash = password::hash_password(&req.new_password)?;
    users::update_password(&state.db, &claims.sub, &new_hash).await?;

    Ok(Json(serde_json::json!({
        "message": "Password changed successfully"
    })))
}
