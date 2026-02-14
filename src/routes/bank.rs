use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Html;
use axum::Json;
use serde::Deserialize;

use crate::auth::extractor::AuthUser;
use crate::categorize;
use crate::db;
use crate::errors::AppError;
use crate::state::AppState;
use crate::sync;

// ---- Provider-agnostic endpoints ----

pub async fn get_banking_config(
    State(state): State<AppState>,
) -> Json<serde_json::Value> {
    let mut providers = Vec::new();
    let mut config = serde_json::json!({});

    if let Some(ref teller_cfg) = state.config.teller {
        providers.push("teller");
        config["teller"] = serde_json::json!({
            "application_id": teller_cfg.application_id,
            "environment": teller_cfg.environment,
        });
    }

    if state.config.plaid.is_some() {
        providers.push("plaid");
        // No secrets exposed — frontend just needs to know plaid is available
        // link_token is fetched via a separate authenticated endpoint
    }

    // SimpleFIN is managed via bankutil, not exposed to the frontend

    config["providers"] = serde_json::json!(providers);
    Json(config)
}

pub async fn list_accounts(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let accounts = db::bank::find_accounts_by_user(&state.db, &claims.sub).await?;
    Ok(Json(serde_json::json!({ "accounts": accounts })))
}

pub async fn delete_account(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(provider_account_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let account = db::bank::find_account_by_provider_id(&state.db, &provider_account_id, &claims.sub)
        .await?
        .ok_or_else(|| AppError::BadRequest("Account not found".to_string()))?;

    let enrollment =
        db::bank::find_enrollment_by_id(&state.db, &account.enrollment_id, &claims.sub)
            .await?
            .ok_or_else(|| AppError::Internal("Enrollment not found".to_string()))?;

    // Check how many active sibling accounts remain for this enrollment
    let all_accounts = db::bank::find_accounts_by_user(&state.db, &claims.sub).await?;
    let sibling_count = all_accounts
        .iter()
        .filter(|a| a.enrollment_id == account.enrollment_id)
        .count();
    let is_last_account = sibling_count <= 1;

    // Call the appropriate provider API to revoke access
    match account.provider.as_str() {
        "teller" => {
            if let Some(ref teller) = state.teller {
                if let Err(e) = teller
                    .delete_account(&enrollment.access_token, &provider_account_id)
                    .await
                {
                    tracing::warn!("Teller API delete failed (may already be removed): {}", e);
                }
            }
        }
        "plaid" => {
            // Plaid removes at the Item level, not individual accounts.
            // We only call remove_item if this is the last account for the enrollment.
            if is_last_account {
                if let Some(ref plaid) = state.plaid {
                    if let Err(e) = plaid.remove_item(&enrollment.access_token).await {
                        tracing::warn!("Plaid API remove_item failed: {}", e);
                    }
                }
            }
        }
        "simplefin" => {
            // SimpleFIN is read-only — no provider API call to revoke
        }
        _ => {}
    }

    db::bank::soft_delete_account(&state.db, &provider_account_id, &claims.sub).await?;

    // If that was the last account, also soft-delete the enrollment
    if is_last_account {
        db::bank::soft_delete_enrollment(&state.db, &account.enrollment_id, &claims.sub).await?;
    }

    Ok(Json(serde_json::json!({ "message": "Account removed" })))
}

pub async fn delete_enrollment(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(enrollment_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let enrollment =
        db::bank::find_enrollment_by_id(&state.db, &enrollment_id, &claims.sub)
            .await?
            .ok_or_else(|| AppError::BadRequest("Enrollment not found".to_string()))?;

    match enrollment.provider.as_str() {
        "teller" => {
            if let Some(ref teller) = state.teller {
                let accounts = db::bank::find_accounts_by_user(&state.db, &claims.sub).await?;
                for acct in accounts.iter().filter(|a| a.enrollment_id == enrollment_id) {
                    if let Err(e) = teller
                        .delete_account(&enrollment.access_token, &acct.provider_account_id)
                        .await
                    {
                        tracing::warn!("Teller API delete failed for {}: {}", acct.provider_account_id, e);
                    }
                }
            }
        }
        "plaid" => {
            if let Some(ref plaid) = state.plaid {
                if let Err(e) = plaid.remove_item(&enrollment.access_token).await {
                    tracing::warn!("Plaid API remove_item failed: {}", e);
                }
            }
        }
        "simplefin" => {
            // SimpleFIN is read-only — no provider API call to revoke
        }
        _ => {}
    }

    db::bank::soft_delete_accounts_by_enrollment(&state.db, &enrollment_id).await?;
    db::bank::soft_delete_enrollment(&state.db, &enrollment_id, &claims.sub).await?;

    Ok(Json(serde_json::json!({ "message": "Enrollment removed" })))
}

// ---- Teller-specific enrollment ----

#[derive(Deserialize)]
pub struct TellerEnrollRequest {
    pub access_token: String,
    pub enrollment_id: String,
    pub institution_name: String,
}

pub async fn teller_enroll(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<TellerEnrollRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let teller = state.teller.as_ref()
        .ok_or_else(|| AppError::BadRequest("Teller provider is not configured".to_string()))?;

    let enrollment_db_id = uuid::Uuid::new_v4().to_string();

    db::bank::create_enrollment(
        &state.db,
        &enrollment_db_id,
        &claims.sub,
        &req.enrollment_id,
        &req.access_token,
        &req.institution_name,
        "teller",
        None,
    )
    .await?;

    let api_accounts = teller.list_accounts(&req.access_token).await?;

    for acct in &api_accounts {
        let account_id = uuid::Uuid::new_v4().to_string();
        db::bank::create_account(
            &state.db,
            &account_id,
            &claims.sub,
            &enrollment_db_id,
            &acct.id,
            &acct.name,
            &acct.account_type,
            &acct.subtype,
            &acct.institution.name,
            acct.last_four.as_deref(),
            &acct.status,
            "teller",
        )
        .await?;
    }

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "message": "Enrollment created" })),
    ))
}

// ---- Plaid-specific endpoints ----

pub async fn plaid_create_link_token(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let plaid = state.plaid.as_ref()
        .ok_or_else(|| AppError::BadRequest("Plaid provider is not configured".to_string()))?;

    let link_token = plaid.create_link_token(&claims.sub).await?;

    Ok(Json(serde_json::json!({ "link_token": link_token })))
}

#[derive(Deserialize)]
pub struct PlaidExchangeRequest {
    pub public_token: String,
    pub institution_name: String,
}

pub async fn plaid_exchange(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<PlaidExchangeRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let plaid = state.plaid.as_ref()
        .ok_or_else(|| AppError::BadRequest("Plaid provider is not configured".to_string()))?;

    let (access_token, item_id) = plaid.exchange_public_token(&req.public_token).await?;

    let enrollment_db_id = uuid::Uuid::new_v4().to_string();

    db::bank::create_enrollment(
        &state.db,
        &enrollment_db_id,
        &claims.sub,
        &item_id,
        &access_token,
        &req.institution_name,
        "plaid",
        Some(&item_id),
    )
    .await?;

    // Fetch accounts from Plaid
    let accounts_resp = plaid.list_accounts(&access_token).await?;

    for acct in &accounts_resp.accounts {
        let account_id = uuid::Uuid::new_v4().to_string();
        db::bank::create_account(
            &state.db,
            &account_id,
            &claims.sub,
            &enrollment_db_id,
            &acct.account_id,
            &acct.name,
            &acct.account_type,
            acct.subtype.as_deref().unwrap_or("unknown"),
            &req.institution_name,
            acct.mask.as_deref(),
            "open",
            "plaid",
        )
        .await?;
    }

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "message": "Enrollment created" })),
    ))
}

// ---- Account subtype management ----

pub async fn list_subtypes(
    State(state): State<AppState>,
    AuthUser(_claims): AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let subtypes = db::bank::get_subtypes(&state.db).await?;
    Ok(Json(serde_json::json!({ "subtypes": subtypes })))
}

#[derive(Deserialize)]
pub struct UpdateSubtypeRequest {
    pub subtype: String,
}

pub async fn update_account_subtype(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(provider_account_id): Path<String>,
    Json(req): Json<UpdateSubtypeRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let updated = db::bank::update_account_subtype(&state.db, &provider_account_id, &claims.sub, &req.subtype).await?;
    if !updated {
        return Err(AppError::BadRequest("Account not found".to_string()));
    }
    Ok(Json(serde_json::json!({ "message": "Subtype updated" })))
}

// ---- Transaction sync ----

pub async fn sync_account(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(account_id): Path<String>,
) -> Result<StatusCode, AppError> {
    let account = db::bank::find_account_by_id(&state.db, &account_id, &claims.sub)
        .await?
        .ok_or_else(|| AppError::BadRequest("Account not found".to_string()))?;

    if account.sync_status == "syncing" {
        return Err(AppError::Conflict("Sync already in progress".to_string()));
    }

    if account.provider != "simplefin" {
        return Err(AppError::BadRequest("Transaction sync is only supported for SimpleFIN accounts".to_string()));
    }

    let simplefin = state.simplefin.clone()
        .ok_or_else(|| AppError::BadRequest("SimpleFIN is not configured".to_string()))?;

    db::bank::set_sync_status(&state.db, &account_id, "syncing").await?;

    let db = state.db.clone();
    let config = state.config.clone();
    let id = account_id.clone();
    tokio::spawn(async move {
        if let Err(e) = sync::sync_simplefin_accounts(&db, &simplefin, &config, &[id.clone()]).await {
            tracing::error!("Sync failed for account {}: {}", id, e);
            let _ = db::bank::set_sync_status(&db, &id, "error").await;
        }
    });

    Ok(StatusCode::ACCEPTED)
}

pub async fn sync_all_accounts(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<StatusCode, AppError> {
    let accounts = db::bank::find_accounts_by_user(&state.db, &claims.sub).await?;

    let simplefin_ids: Vec<String> = accounts
        .iter()
        .filter(|a| a.provider == "simplefin" && a.sync_status != "syncing")
        .map(|a| a.id.clone())
        .collect();

    if simplefin_ids.is_empty() {
        return Ok(StatusCode::OK);
    }

    let simplefin = state.simplefin.clone()
        .ok_or_else(|| AppError::BadRequest("SimpleFIN is not configured".to_string()))?;

    for id in &simplefin_ids {
        db::bank::set_sync_status(&state.db, id, "syncing").await?;
    }

    let db = state.db.clone();
    let config = state.config.clone();
    let ids = simplefin_ids.clone();
    tokio::spawn(async move {
        if let Err(e) = sync::sync_simplefin_accounts(&db, &simplefin, &config, &ids).await {
            tracing::error!("Sync all failed: {}", e);
            for id in &ids {
                let _ = db::bank::set_sync_status(&db, id, "error").await;
            }
        }
    });

    Ok(StatusCode::ACCEPTED)
}

// ---- Transaction listing ----

#[derive(Deserialize)]
pub struct TransactionQuery {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub sort: Option<String>,
    pub order: Option<String>,
    pub category: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub search: Option<String>,
}

pub async fn list_transactions(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(account_id): Path<String>,
    Query(query): Query<TransactionQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let _account = db::bank::find_account_by_id(&state.db, &account_id, &claims.sub)
        .await?
        .ok_or_else(|| AppError::BadRequest("Account not found".to_string()))?;

    let limit = query.limit.unwrap_or(100).min(500);
    let offset = query.offset.unwrap_or(0);

    let sort_col = match query.sort.as_deref() {
        Some("description") => "description",
        Some("payee") => "payee",
        Some("amount") => "amount",
        Some("category") => "category",
        _ => "posted_at",
    };
    let sort_order = match query.order.as_deref() {
        Some("asc") => "ASC",
        _ => "DESC",
    };

    let transactions = db::bank::find_transactions_by_account(
        &state.db, &account_id, limit, offset, sort_col, sort_order,
        query.category.as_deref(), query.date_from.as_deref(), query.date_to.as_deref(),
        query.search.as_deref(),
    )
    .await?;
    let total = db::bank::count_transactions_by_account(
        &state.db, &account_id,
        query.category.as_deref(), query.date_from.as_deref(), query.date_to.as_deref(),
        query.search.as_deref(),
    ).await?;

    Ok(Json(serde_json::json!({
        "transactions": transactions,
        "total": total,
        "limit": limit,
        "offset": offset,
    })))
}

pub async fn list_all_transactions(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Query(query): Query<TransactionQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let limit = query.limit.unwrap_or(100).min(500);
    let offset = query.offset.unwrap_or(0);

    let sort_col = match query.sort.as_deref() {
        Some("description") => "t.description",
        Some("payee") => "t.payee",
        Some("amount") => "t.amount",
        Some("category") => "t.category",
        Some("account_name") => "a.name",
        _ => "t.posted_at",
    };
    let sort_order = match query.order.as_deref() {
        Some("asc") => "ASC",
        _ => "DESC",
    };

    let transactions = db::bank::find_transactions_by_user(
        &state.db, &claims.sub, limit, offset, sort_col, sort_order,
        query.category.as_deref(), query.date_from.as_deref(), query.date_to.as_deref(),
        query.search.as_deref(),
    )
    .await?;
    let total = db::bank::count_transactions_by_user(
        &state.db, &claims.sub,
        query.category.as_deref(), query.date_from.as_deref(), query.date_to.as_deref(),
        query.search.as_deref(),
    ).await?;

    Ok(Json(serde_json::json!({
        "transactions": transactions,
        "total": total,
        "limit": limit,
        "offset": offset,
    })))
}

// ---- CSV import ----

#[derive(Deserialize)]
pub struct ImportTransaction {
    pub posted_at: String,
    pub description: String,
    pub amount: String,
    pub payee: Option<String>,
    pub memo: Option<String>,
}

#[derive(Deserialize)]
pub struct ImportRequest {
    pub transactions: Vec<ImportTransaction>,
}

pub async fn import_transactions(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(account_id): Path<String>,
    Json(body): Json<ImportRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    let _account = db::bank::find_account_by_id(&state.db, &account_id, &claims.sub)
        .await?
        .ok_or_else(|| AppError::BadRequest("Account not found".to_string()))?;

    let mut imported = 0u32;
    let mut skipped = 0u32;

    // Track how many of each (date, amount, description) combo we've seen in this batch
    let mut batch_counts: HashMap<(String, String, String), i64> = HashMap::new();

    for txn in &body.transactions {
        let posted_at = chrono::NaiveDate::parse_from_str(&txn.posted_at, "%Y-%m-%d")
            .map_err(|_| AppError::BadRequest(format!("Invalid date: {}", txn.posted_at)))?;

        // Normalize whitespace: collapse runs of whitespace to single space, trim
        let norm_desc: String = txn.description.split_whitespace().collect::<Vec<&str>>().join(" ");
        let key = (txn.posted_at.clone(), txn.amount.clone(), norm_desc.clone());
        let batch_so_far = batch_counts.get(&key).copied().unwrap_or(0);

        let existing_count = db::bank::count_matching_transactions(
            &state.db,
            &account_id,
            posted_at,
            &txn.amount,
            &norm_desc,
        )
        .await?;

        if existing_count > batch_so_far {
            // DB already has enough rows to cover this occurrence
            skipped += 1;
            *batch_counts.entry(key).or_insert(0) += 1;
            continue;
        }

        let amt: f64 = txn.amount.parse().unwrap_or(0.0);
        let category = categorize::categorize_transaction(&txn.description, txn.payee.as_deref(), amt);

        let id = uuid::Uuid::new_v4().to_string();
        db::bank::upsert_transaction(
            &state.db,
            &id,
            &account_id,
            &id,
            &txn.amount,
            Some(posted_at),
            Some(posted_at),
            &txn.description,
            txn.payee.as_deref(),
            txn.memo.as_deref(),
            "posted",
            "csv",
            Some(&category),
        )
        .await?;
        imported += 1;
        *batch_counts.entry(key).or_insert(0) += 1;
    }

    Ok(Json(serde_json::json!({
        "imported": imported,
        "skipped": skipped,
    })))
}

pub async fn delete_transaction(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(transaction_id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Verify the transaction belongs to an account owned by this user
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT t.account_id FROM transactions t \
         JOIN bank_accounts a ON t.account_id = a.id \
         WHERE t.id = ? AND a.user_id = ? AND t.deleted_at IS NULL AND a.deleted_at IS NULL",
    )
    .bind(&transaction_id)
    .bind(&claims.sub)
    .fetch_optional(&state.db)
    .await?;

    let (account_id,) = row.ok_or_else(|| AppError::BadRequest("Transaction not found".to_string()))?;

    db::bank::soft_delete_transaction(&state.db, &transaction_id, &account_id).await?;

    Ok(Json(serde_json::json!({ "message": "Transaction deleted" })))
}

#[derive(Deserialize)]
pub struct UpdateCategoryRequest {
    pub category: String,
}

pub async fn update_transaction_category(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(transaction_id): Path<String>,
    Json(req): Json<UpdateCategoryRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Verify ownership
    let row: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM transactions t \
         JOIN bank_accounts a ON t.account_id = a.id \
         WHERE t.id = ? AND a.user_id = ? AND t.deleted_at IS NULL AND a.deleted_at IS NULL",
    )
    .bind(&transaction_id)
    .bind(&claims.sub)
    .fetch_optional(&state.db)
    .await?;

    if row.is_none() {
        return Err(AppError::BadRequest("Transaction not found".to_string()));
    }

    db::bank::update_transaction_category(&state.db, &transaction_id, &req.category).await?;

    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn list_categories() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "categories": categorize::ALL_CATEGORIES }))
}

#[derive(Deserialize)]
pub struct SpendingQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

pub async fn get_spending(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Query(query): Query<SpendingQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let spending = db::bank::get_spending_by_category(
        &state.db,
        &claims.sub,
        query.date_from.as_deref(),
        query.date_to.as_deref(),
    )
    .await?;
    let (min_date, max_date) = db::bank::get_expense_date_range(
        &state.db,
        &claims.sub,
        query.date_from.as_deref(),
        query.date_to.as_deref(),
    )
    .await?;
    Ok(Json(serde_json::json!({
        "spending": spending,
        "date_from": min_date,
        "date_to": max_date,
    })))
}

pub async fn get_spending_history(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let history = db::bank::get_monthly_totals(&state.db, &claims.sub).await?;
    Ok(Json(serde_json::json!({ "history": history })))
}

// ---- Account page (static HTML) ----

pub async fn serve_account_page(
    State(state): State<AppState>,
) -> Html<String> {
    let path = format!("{}/account.html", state.config.server.static_dir);
    match tokio::fs::read_to_string(&path).await {
        Ok(body) => Html(body),
        Err(_) => Html("Not Found".to_string()),
    }
}

// ---- Recurring transactions ----

pub async fn list_recurring(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let recurring = db::bank::list_recurring(&state.db, &claims.sub).await?;
    Ok(Json(serde_json::json!({ "recurring": recurring })))
}

pub async fn detect_recurring(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
) -> Result<Json<serde_json::Value>, AppError> {
    let txns = db::bank::fetch_transactions_for_analysis(&state.db, &claims.sub).await?;
    let deleted_keys = db::bank::get_deleted_recurring_keys(&state.db, &claims.sub).await?;
    let deleted_set: std::collections::HashSet<&str> =
        deleted_keys.iter().map(|s| s.as_str()).collect();

    // Group transactions by normalized key
    struct GroupData {
        description: String,
        payee: Option<String>,
        amounts: Vec<f64>,
        dates: Vec<chrono::NaiveDate>,
    }

    let mut groups: HashMap<String, GroupData> = HashMap::new();

    for txn in &txns {
        let key = match &txn.payee {
            Some(p) if !p.trim().is_empty() => p.trim().to_lowercase(),
            _ => txn.description.trim().to_lowercase(),
        };

        if deleted_set.contains(key.as_str()) {
            continue;
        }

        let amount: f64 = txn.amount.parse().unwrap_or(0.0);

        let group = groups.entry(key).or_insert_with(|| GroupData {
            description: txn.description.clone(),
            payee: txn.payee.clone(),
            amounts: Vec::new(),
            dates: Vec::new(),
        });

        group.amounts.push(amount);
        group.dates.push(txn.posted_at);
        // Keep the most recent description/payee
        group.description = txn.description.clone();
        group.payee = txn.payee.clone();
    }

    let mut found = 0u32;
    for (match_key, group) in &groups {
        if let Some(frequency) = classify_frequency(&group.dates) {
            let min_amount = group.amounts.iter().cloned().fold(f64::INFINITY, f64::min);
            let max_amount = group.amounts.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let avg_amount = group.amounts.iter().sum::<f64>() / group.amounts.len() as f64;
            let last_seen = *group.dates.iter().max().unwrap();

            let id = uuid::Uuid::new_v4().to_string();
            db::bank::upsert_recurring(
                &state.db,
                &id,
                &claims.sub,
                match_key,
                &group.description,
                group.payee.as_deref(),
                &frequency,
                min_amount,
                max_amount,
                avg_amount,
                group.amounts.len() as i32,
                last_seen,
            )
            .await?;
            found += 1;
        } else if group.amounts.len() >= 3 {
            // If frequency detection failed, try splitting by exact amount.
            // This handles cases like two different bills from the same payee
            // (e.g. Cricket Wireless $35 and $50 on different days each month).
            let mut by_amount: HashMap<String, (Vec<f64>, Vec<chrono::NaiveDate>)> =
                HashMap::new();
            for (amt, date) in group.amounts.iter().zip(group.dates.iter()) {
                let amt_key = format!("{:.2}", amt);
                let entry = by_amount
                    .entry(amt_key)
                    .or_insert_with(|| (Vec::new(), Vec::new()));
                entry.0.push(*amt);
                entry.1.push(*date);
            }
            if by_amount.len() > 1 {
                for (amt_key, (amounts, dates)) in &by_amount {
                    if let Some(frequency) = classify_frequency(dates) {
                        let sub_key = format!("{}|{}", match_key, amt_key);
                        if deleted_set.contains(sub_key.as_str()) {
                            continue;
                        }
                        let min_amount =
                            amounts.iter().cloned().fold(f64::INFINITY, f64::min);
                        let max_amount =
                            amounts.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                        let avg_amount =
                            amounts.iter().sum::<f64>() / amounts.len() as f64;
                        let last_seen = *dates.iter().max().unwrap();

                        let id = uuid::Uuid::new_v4().to_string();
                        db::bank::upsert_recurring(
                            &state.db,
                            &id,
                            &claims.sub,
                            &sub_key,
                            &group.description,
                            group.payee.as_deref(),
                            &frequency,
                            min_amount,
                            max_amount,
                            avg_amount,
                            amounts.len() as i32,
                            last_seen,
                        )
                        .await?;
                        found += 1;
                    }
                }
            }
        }
    }

    let recurring = db::bank::list_recurring(&state.db, &claims.sub).await?;
    Ok(Json(serde_json::json!({
        "recurring": recurring,
        "detected": found,
    })))
}

pub async fn dismiss_recurring(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let updated = db::bank::dismiss_recurring(&state.db, &id, &claims.sub).await?;
    if !updated {
        return Err(AppError::BadRequest("Recurring entry not found".to_string()));
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct MergeRequest {
    pub parent_id: String,
    pub child_ids: Vec<String>,
}

pub async fn merge_recurring_handler(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<MergeRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if req.child_ids.is_empty() {
        return Err(AppError::BadRequest("No items to merge".to_string()));
    }
    if req.child_ids.contains(&req.parent_id) {
        return Err(AppError::BadRequest("Parent cannot be in child list".to_string()));
    }

    let affected = db::bank::merge_recurring(
        &state.db,
        &req.parent_id,
        &req.child_ids,
        &claims.sub,
    )
    .await?;

    let recurring = db::bank::list_recurring(&state.db, &claims.sub).await?;
    Ok(Json(serde_json::json!({
        "recurring": recurring,
        "merged": affected,
    })))
}

pub async fn unmerge_recurring(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let updated = db::bank::unmerge_recurring(&state.db, &id, &claims.sub).await?;
    if !updated {
        return Err(AppError::BadRequest("Entry not found or not merged".to_string()));
    }
    let recurring = db::bank::list_recurring(&state.db, &claims.sub).await?;
    Ok(Json(serde_json::json!({ "recurring": recurring })))
}

pub async fn list_recurring_children(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let children = db::bank::list_recurring_children(&state.db, &id, &claims.sub).await?;
    Ok(Json(serde_json::json!({ "children": children })))
}

fn classify_frequency(dates: &[chrono::NaiveDate]) -> Option<String> {
    if dates.len() < 3 {
        return None;
    }

    let mut sorted = dates.to_vec();
    sorted.sort();
    sorted.dedup();

    if sorted.len() < 3 {
        return None;
    }

    let gaps: Vec<i64> = sorted
        .windows(2)
        .map(|w| (w[1] - w[0]).num_days())
        .filter(|&g| g > 3)
        .collect();

    if gaps.len() < 2 {
        return None;
    }

    let mut sorted_gaps = gaps.clone();
    sorted_gaps.sort();
    let median = sorted_gaps[sorted_gaps.len() / 2];

    let mean = gaps.iter().sum::<i64>() as f64 / gaps.len() as f64;
    let variance = gaps
        .iter()
        .map(|&g| (g as f64 - mean).powi(2))
        .sum::<f64>()
        / gaps.len() as f64;
    let std_dev = variance.sqrt();

    if mean > 0.0 && std_dev / mean > 0.5 {
        return None;
    }

    match median {
        5..=10 => Some("Weekly".to_string()),
        11..=18 => Some("Biweekly".to_string()),
        25..=40 => Some("Monthly".to_string()),
        80..=100 => Some("Quarterly".to_string()),
        160..=200 => Some("Semi-Annual".to_string()),
        340..=400 => Some("Annual".to_string()),
        _ => None,
    }
}
