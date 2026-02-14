use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::auth::token::{validate_token, Claims};
use crate::errors::AppError;
use crate::state::AppState;

/// Axum extractor that validates the JWT Bearer token from the Authorization header.
/// Use as a handler parameter to protect routes: `AuthUser(claims): AuthUser`
pub struct AuthUser(pub Claims);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing authorization header".to_string()))?;

        let token = header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Invalid authorization format".to_string()))?;

        let claims = validate_token(token, &state.config.auth.jwt_secret)?;
        Ok(AuthUser(claims))
    }
}
