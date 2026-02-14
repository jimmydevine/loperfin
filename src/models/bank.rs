use serde::{Deserialize, Serialize};

/// Database model for a bank enrollment (one per bank connection, any provider)
#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct BankEnrollment {
    pub id: String,
    pub user_id: String,
    pub enrollment_id: String,
    #[serde(skip_serializing)]
    pub access_token: String,
    pub institution_name: String,
    pub created_at: chrono::NaiveDateTime,
    pub provider: String,
    #[serde(skip_serializing)]
    pub item_id: Option<String>,
    #[serde(skip_serializing)]
    pub deleted_at: Option<chrono::NaiveDateTime>,
}

/// Database model for a bank account (any provider)
#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct BankAccount {
    pub id: String,
    pub user_id: String,
    pub enrollment_id: String,
    pub provider_account_id: String,
    pub name: String,
    pub account_type: String,
    pub account_subtype: String,
    pub institution_name: String,
    pub last_four: Option<String>,
    pub status: String,
    pub created_at: chrono::NaiveDateTime,
    pub provider: String,
    #[serde(skip_serializing)]
    pub deleted_at: Option<chrono::NaiveDateTime>,
    pub last_synced_at: Option<chrono::NaiveDateTime>,
    pub sync_status: String,
    pub balance: Option<String>,
    pub available_balance: Option<String>,
    pub balance_date: Option<chrono::NaiveDateTime>,
}

/// Database model for a transaction
#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct Transaction {
    pub id: String,
    pub account_id: String,
    pub provider_transaction_id: String,
    pub amount: String,
    pub posted_at: Option<chrono::NaiveDate>,
    pub transacted_at: Option<chrono::NaiveDate>,
    pub description: String,
    pub payee: Option<String>,
    pub memo: Option<String>,
    pub status: String,
    pub provider: String,
    pub category: Option<String>,
    pub created_at: chrono::NaiveDateTime,
}

/// Transaction joined with account name (for all-transactions view)
#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct UserTransaction {
    pub id: String,
    pub account_id: String,
    pub account_name: String,
    pub provider_transaction_id: String,
    pub amount: String,
    pub posted_at: Option<chrono::NaiveDate>,
    pub transacted_at: Option<chrono::NaiveDate>,
    pub description: String,
    pub payee: Option<String>,
    pub memo: Option<String>,
    pub status: String,
    pub provider: String,
    pub category: Option<String>,
    pub created_at: chrono::NaiveDateTime,
}

/// Detected recurring transaction pattern
#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct RecurringTransaction {
    pub id: String,
    pub user_id: String,
    pub match_key: String,
    pub description: String,
    pub payee: Option<String>,
    pub frequency: String,
    pub min_amount: String,
    pub max_amount: String,
    pub avg_amount: String,
    pub transaction_count: i32,
    pub last_seen: Option<chrono::NaiveDate>,
    pub parent_id: Option<String>,
    pub children_count: i32,
    #[serde(skip_serializing)]
    pub deleted_at: Option<chrono::NaiveDateTime>,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

/// Spending summary per category
#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct CategorySpending {
    pub category: String,
    pub total_amount: String,
    pub transaction_count: i64,
    pub months: i64,
}

/// Monthly income/expense totals for spending history
#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct MonthlyTotal {
    pub month: String,
    pub income: String,
    pub expenses: String,
}

/// Teller API response for an account
#[derive(Debug, Deserialize)]
pub struct TellerApiAccount {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: String,
    pub subtype: String,
    pub institution: TellerApiInstitution,
    pub last_four: Option<String>,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct TellerApiInstitution {
    pub name: String,
}
