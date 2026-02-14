use axum::routing::{delete, get, post, put};
use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

use crate::state::AppState;

mod asset;
mod auth;
mod bank;
mod budget;
mod user;

pub fn create_router(state: AppState, static_dir: &str) -> Router {
    Router::new()
        // API routes
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/register", post(auth::register))
        .route(
            "/api/v1/auth/forgot-password",
            post(auth::forgot_password),
        )
        .route(
            "/api/v1/auth/reset-password",
            post(auth::reset_password),
        )
        .route("/api/v1/user/profile", get(user::get_profile).put(user::update_profile))
        .route("/api/v1/user/password", put(user::change_password))
        // Banking routes (provider-agnostic)
        .route("/api/v1/banking/config", get(bank::get_banking_config))
        .route("/api/v1/banking/accounts", get(bank::list_accounts))
        .route("/api/v1/banking/accounts/{provider_account_id}", delete(bank::delete_account))
        .route("/api/v1/banking/subtypes", get(bank::list_subtypes))
        .route("/api/v1/banking/accounts/{provider_account_id}/subtype", put(bank::update_account_subtype))
        .route("/api/v1/banking/enrollments/{id}", delete(bank::delete_enrollment))
        // Transaction sync
        .route("/api/v1/banking/accounts/{id}/sync", post(bank::sync_account))
        .route("/api/v1/banking/sync", post(bank::sync_all_accounts))
        .route("/api/v1/banking/accounts/{id}/transactions", get(bank::list_transactions))
        .route("/api/v1/banking/accounts/{id}/import", post(bank::import_transactions))
        .route("/api/v1/banking/transactions", get(bank::list_all_transactions))
        .route("/api/v1/banking/transactions/{id}", delete(bank::delete_transaction))
        .route("/api/v1/banking/transactions/{id}/category", put(bank::update_transaction_category))
        .route("/api/v1/banking/categories", get(bank::list_categories))
        .route("/api/v1/banking/spending/history", get(bank::get_spending_history))
        .route("/api/v1/banking/spending", get(bank::get_spending))
        .route("/api/v1/banking/recurring", get(bank::list_recurring))
        .route("/api/v1/banking/recurring/detect", post(bank::detect_recurring))
        .route("/api/v1/banking/recurring/merge", post(bank::merge_recurring_handler))
        .route("/api/v1/banking/recurring/{id}/children", get(bank::list_recurring_children))
        .route("/api/v1/banking/recurring/{id}/merge", delete(bank::unmerge_recurring))
        .route("/api/v1/banking/recurring/{id}", delete(bank::dismiss_recurring))
        // Teller-specific enrollment
        .route("/api/v1/banking/teller/enroll", post(bank::teller_enroll))
        // Plaid-specific endpoints
        .route("/api/v1/banking/plaid/link-token", post(bank::plaid_create_link_token))
        .route("/api/v1/banking/plaid/exchange", post(bank::plaid_exchange))
        // Asset routes (vin-decode before {id} to avoid path capture)
        .route("/api/v1/assets", get(asset::list_assets).post(asset::create_asset))
        .route("/api/v1/assets/vin-decode", post(asset::decode_vin_handler))
        .route("/api/v1/assets/{id}/refresh", post(asset::refresh_asset_value))
        .route("/api/v1/assets/{id}", delete(asset::delete_asset))
        // Budget routes
        .route("/api/v1/budgets", get(budget::list_budgets).post(budget::create_budget))
        .route("/api/v1/budgets/{id}", put(budget::update_budget).delete(budget::delete_budget))
        // Account page (dynamic path, served as static HTML)
        .route("/accounts/{id}", get(bank::serve_account_page))
        .with_state(state)
        // Static page routes (clean URLs)
        .route_service("/", ServeFile::new(format!("{}/index.html", static_dir)))
        .route_service("/dashboard", ServeFile::new(format!("{}/dashboard.html", static_dir)))
        .route_service("/settings", ServeFile::new(format!("{}/settings.html", static_dir)))
        .route_service("/transactions", ServeFile::new(format!("{}/transactions.html", static_dir)))
        .route_service("/spending/historical", ServeFile::new(format!("{}/spending-historical.html", static_dir)))
        .route_service("/spending/category", ServeFile::new(format!("{}/spending-category.html", static_dir)))
        .route_service("/spending/projected", ServeFile::new(format!("{}/spending-projected.html", static_dir)))
        .route_service("/assets", ServeFile::new(format!("{}/assets.html", static_dir)))
        .route_service("/budgets", ServeFile::new(format!("{}/budgets.html", static_dir)))
        .route_service("/recurring", ServeFile::new(format!("{}/recurring.html", static_dir)))
        .route_service("/register", ServeFile::new(format!("{}/register.html", static_dir)))
        .route_service("/forgot-password", ServeFile::new(format!("{}/forgot-password.html", static_dir)))
        // Static assets
        .nest_service("/css", ServeDir::new(format!("{}/css", static_dir)))
        .nest_service("/js", ServeDir::new(format!("{}/js", static_dir)))
}
