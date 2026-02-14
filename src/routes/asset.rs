use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;

use crate::auth::extractor::AuthUser;
use crate::db;
use crate::errors::AppError;
use crate::state::AppState;
use crate::valuation;

/// Record a valuation snapshot in asset_history (non-fatal on failure).
async fn record_asset_history(
    pool: &sqlx::MySqlPool,
    asset_id: &str,
    value: &str,
    value_low: Option<&str>,
    value_high: Option<&str>,
) {
    let history_id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().naive_utc();
    let _ = db::asset::insert_asset_history(pool, &history_id, asset_id, value, value_low, value_high, now).await;
}

#[derive(Deserialize)]
pub struct CreateAssetRequest {
    pub name: String,
    pub asset_type: String,
    // Property
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip: Option<String>,
    // Automobile
    pub vin: Option<String>,
    pub year: Option<i32>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub trim_level: Option<String>,
    pub mileage: Option<i32>,
}

#[derive(Deserialize)]
pub struct VinDecodeRequest {
    pub vin: String,
}

pub async fn list_assets(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let assets = db::asset::find_assets_by_user(&state.db, &claims.sub).await?;
    Ok(Json(serde_json::json!({ "assets": assets })))
}

pub async fn create_asset(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<CreateAssetRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let name = req.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::BadRequest("Name is required".to_string()));
    }

    let asset_type = req.asset_type.trim().to_lowercase();
    if asset_type != "property" && asset_type != "automobile" {
        return Err(AppError::BadRequest(
            "Asset type must be 'property' or 'automobile'".to_string(),
        ));
    }

    let id = uuid::Uuid::new_v4().to_string();

    db::asset::create_asset(
        &state.db,
        &id,
        &claims.sub,
        &name,
        &asset_type,
        req.address.as_deref(),
        req.city.as_deref(),
        req.state.as_deref(),
        req.zip.as_deref(),
        req.vin.as_deref(),
        req.year,
        req.make.as_deref(),
        req.model.as_deref(),
        req.trim_level.as_deref(),
        req.mileage,
    )
    .await?;

    // Attempt valuation (non-fatal if it fails)
    let mut valuation_error: Option<String> = None;

    if asset_type == "property" {
        if let (Some(ref addr), Some(ref city), Some(ref st), Some(ref zip)) =
            (&req.address, &req.city, &req.state, &req.zip)
        {
            if let Some(ref rc) = state.config.rentcast {
                match valuation::get_property_value(&rc.api_key, addr, city, st, zip).await {
                    Ok(val) => {
                        if let Some(price) = val.price {
                            let val_str = format!("{:.2}", price);
                            let low_str = val.price_range_low.as_ref().map(|v| format!("{:.2}", v));
                            let high_str = val.price_range_high.as_ref().map(|v| format!("{:.2}", v));
                            let _ = db::asset::update_asset_value(
                                &state.db,
                                &id,
                                &val_str,
                                low_str.as_deref(),
                                high_str.as_deref(),
                            )
                            .await;
                            record_asset_history(&state.db, &id, &val_str, low_str.as_deref(), high_str.as_deref()).await;
                        }
                    }
                    Err(e) => {
                        tracing::warn!("Property valuation failed: {}", e);
                        valuation_error = Some(format!("Value lookup failed: {}", e));
                    }
                }
            }
        }
    } else if asset_type == "automobile" {
        if let Some(ref rv) = state.config.rapidapi_vehicle {
            match valuation::get_vehicle_value(
                &rv.api_key,
                &rv.api_host,
                req.vin.as_deref(),
                req.year,
                req.make.as_deref(),
                req.model.as_deref(),
                req.mileage,
            )
            .await
            {
                Ok(val) => {
                    if let Some(value) = val.value() {
                        let val_str = format!("{:.2}", value);
                        let low_str = val.low().as_ref().map(|v| format!("{:.2}", v));
                        let high_str = val.high().as_ref().map(|v| format!("{:.2}", v));
                        let _ = db::asset::update_asset_value(
                            &state.db,
                            &id,
                            &val_str,
                            low_str.as_deref(),
                            high_str.as_deref(),
                        )
                        .await;
                        record_asset_history(&state.db, &id, &val_str, low_str.as_deref(), high_str.as_deref()).await;
                    }
                }
                Err(e) => {
                    tracing::warn!("Vehicle valuation failed: {}", e);
                    valuation_error = Some(format!("Value lookup failed: {}", e));
                }
            }
        }
    }

    let asset = db::asset::find_asset_by_id(&state.db, &id, &claims.sub)
        .await?
        .ok_or_else(|| AppError::Internal("Failed to read created asset".to_string()))?;

    let mut resp = serde_json::json!({ "asset": asset });
    if let Some(err) = valuation_error {
        resp["valuation_warning"] = serde_json::json!(err);
    }

    Ok((StatusCode::CREATED, Json(resp)))
}

pub async fn refresh_asset_value(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let asset = db::asset::find_asset_by_id(&state.db, &id, &claims.sub)
        .await?
        .ok_or_else(|| AppError::BadRequest("Asset not found".to_string()))?;

    if asset.asset_type == "property" {
        let rc = state
            .config
            .rentcast
            .as_ref()
            .ok_or_else(|| AppError::BadRequest("RentCast not configured".to_string()))?;

        let addr = asset
            .address
            .as_deref()
            .ok_or_else(|| AppError::BadRequest("No address on file".to_string()))?;
        let city = asset.city.as_deref().unwrap_or("");
        let st = asset.state.as_deref().unwrap_or("");
        let zip = asset.zip.as_deref().unwrap_or("");

        let val = valuation::get_property_value(&rc.api_key, addr, city, st, zip)
            .await
            .map_err(|e| AppError::Internal(format!("RentCast error: {}", e)))?;

        if let Some(price) = val.price {
            let val_str = format!("{:.2}", price);
            let low_str = val.price_range_low.as_ref().map(|v| format!("{:.2}", v));
            let high_str = val.price_range_high.as_ref().map(|v| format!("{:.2}", v));
            db::asset::update_asset_value(
                &state.db,
                &id,
                &val_str,
                low_str.as_deref(),
                high_str.as_deref(),
            )
            .await?;
            record_asset_history(&state.db, &id, &val_str, low_str.as_deref(), high_str.as_deref()).await;
        } else {
            return Err(AppError::BadRequest(
                "No valuation returned for this property".to_string(),
            ));
        }
    } else if asset.asset_type == "automobile" {
        let rv = state
            .config
            .rapidapi_vehicle
            .as_ref()
            .ok_or_else(|| {
                AppError::BadRequest("Vehicle valuation API not configured".to_string())
            })?;

        let val = valuation::get_vehicle_value(
            &rv.api_key,
            &rv.api_host,
            asset.vin.as_deref(),
            asset.year,
            asset.make.as_deref(),
            asset.model.as_deref(),
            asset.mileage,
        )
        .await
        .map_err(|e| AppError::Internal(format!("Vehicle API error: {}", e)))?;

        if let Some(value) = val.value() {
            let val_str = format!("{:.2}", value);
            let low_str = val.low().as_ref().map(|v| format!("{:.2}", v));
            let high_str = val.high().as_ref().map(|v| format!("{:.2}", v));
            db::asset::update_asset_value(
                &state.db,
                &id,
                &val_str,
                low_str.as_deref(),
                high_str.as_deref(),
            )
            .await?;
            record_asset_history(&state.db, &id, &val_str, low_str.as_deref(), high_str.as_deref()).await;
        } else {
            return Err(AppError::BadRequest(
                "No valuation returned for this vehicle".to_string(),
            ));
        }
    }

    let updated = db::asset::find_asset_by_id(&state.db, &id, &claims.sub)
        .await?
        .ok_or_else(|| AppError::Internal("Asset not found after update".to_string()))?;

    Ok(Json(serde_json::json!({ "asset": updated })))
}

pub async fn delete_asset(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let deleted = db::asset::soft_delete_asset(&state.db, &id, &claims.sub).await?;
    if !deleted {
        return Err(AppError::BadRequest("Asset not found".to_string()));
    }
    Ok(Json(serde_json::json!({ "message": "Asset deleted" })))
}

pub async fn decode_vin_handler(
    State(_state): State<AppState>,
    AuthUser(_claims): AuthUser,
    Json(req): Json<VinDecodeRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let vin = req.vin.trim().to_uppercase();
    if vin.len() != 17 {
        return Err(AppError::BadRequest("VIN must be 17 characters".to_string()));
    }

    let result = valuation::decode_vin(&vin)
        .await
        .map_err(|e| AppError::Internal(format!("VIN decode error: {}", e)))?;

    let year: Option<i32> = result
        .model_year
        .as_deref()
        .and_then(|y| y.parse().ok());

    Ok(Json(serde_json::json!({
        "year": year,
        "make": result.make,
        "model": result.model,
        "trim": result.trim,
    })))
}
