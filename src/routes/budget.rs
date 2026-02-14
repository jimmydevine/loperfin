use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

use crate::auth::extractor::AuthUser;
use crate::db;
use crate::errors::AppError;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct CreateBudgetRequest {
    pub category: String,
    pub amount: f64,
}

#[derive(Deserialize)]
pub struct UpdateBudgetRequest {
    pub amount: f64,
}

pub async fn list_budgets(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let budgets = db::budget::list_budgets(&state.db, &claims.sub).await?;
    Ok(Json(serde_json::json!({ "budgets": budgets })))
}

pub async fn create_budget(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<CreateBudgetRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let category = req.category.trim().to_string();
    if category.is_empty() {
        return Err(AppError::BadRequest("Category is required".to_string()));
    }
    if req.amount <= 0.0 {
        return Err(AppError::BadRequest("Amount must be positive".to_string()));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let amount_str = format!("{:.2}", req.amount);

    db::budget::create_budget(&state.db, &id, &claims.sub, &category, &amount_str).await?;

    let budget = db::budget::find_budget_by_id(&state.db, &id, &claims.sub)
        .await?
        .ok_or_else(|| AppError::Internal("Failed to read created budget".to_string()))?;

    Ok((StatusCode::CREATED, Json(serde_json::json!({ "budget": budget }))))
}

pub async fn update_budget(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
    Json(req): Json<UpdateBudgetRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if req.amount <= 0.0 {
        return Err(AppError::BadRequest("Amount must be positive".to_string()));
    }

    let amount_str = format!("{:.2}", req.amount);
    let updated = db::budget::update_budget(&state.db, &id, &claims.sub, &amount_str).await?;
    if !updated {
        return Err(AppError::BadRequest("Budget not found".to_string()));
    }

    let budget = db::budget::find_budget_by_id(&state.db, &id, &claims.sub)
        .await?
        .ok_or_else(|| AppError::Internal("Budget not found after update".to_string()))?;

    Ok(Json(serde_json::json!({ "budget": budget })))
}

pub async fn delete_budget(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let deleted = db::budget::delete_budget(&state.db, &id, &claims.sub).await?;
    if !deleted {
        return Err(AppError::BadRequest("Budget not found".to_string()));
    }
    Ok(Json(serde_json::json!({ "message": "Budget deleted" })))
}
