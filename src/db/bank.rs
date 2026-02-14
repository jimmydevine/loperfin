use sqlx::MySqlPool;

use crate::models::bank::{BankAccount, BankEnrollment, CategorySpending, MonthlyTotal, Transaction};

/// SELECT columns for bank_accounts, casting DECIMAL fields to CHAR for String mapping.
const BANK_ACCOUNT_COLS: &str = "\
    id, user_id, enrollment_id, provider_account_id, name, account_type, \
    account_subtype, institution_name, last_four, status, created_at, provider, \
    deleted_at, last_synced_at, sync_status, \
    CAST(balance AS CHAR) as balance, \
    CAST(available_balance AS CHAR) as available_balance, \
    balance_date";

pub async fn create_enrollment(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
    enrollment_id: &str,
    access_token: &str,
    institution_name: &str,
    provider: &str,
    item_id: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO bank_enrollments (id, user_id, enrollment_id, access_token, institution_name, provider, item_id) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(user_id)
    .bind(enrollment_id)
    .bind(access_token)
    .bind(institution_name)
    .bind(provider)
    .bind(item_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_enrollment_by_id(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
) -> Result<Option<BankEnrollment>, sqlx::Error> {
    sqlx::query_as::<_, BankEnrollment>(
        "SELECT * FROM bank_enrollments WHERE id = ? AND user_id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn find_enrollment_by_provider(
    pool: &MySqlPool,
    user_id: &str,
    provider: &str,
) -> Result<Option<BankEnrollment>, sqlx::Error> {
    sqlx::query_as::<_, BankEnrollment>(
        "SELECT * FROM bank_enrollments WHERE user_id = ? AND provider = ? AND deleted_at IS NULL",
    )
    .bind(user_id)
    .bind(provider)
    .fetch_optional(pool)
    .await
}

pub async fn find_enrollment_by_provider_global(
    pool: &MySqlPool,
    provider: &str,
) -> Result<Option<BankEnrollment>, sqlx::Error> {
    sqlx::query_as::<_, BankEnrollment>(
        "SELECT * FROM bank_enrollments WHERE provider = ? AND deleted_at IS NULL LIMIT 1",
    )
    .bind(provider)
    .fetch_optional(pool)
    .await
}

pub async fn find_accounts_by_enrollment(
    pool: &MySqlPool,
    enrollment_id: &str,
) -> Result<Vec<BankAccount>, sqlx::Error> {
    sqlx::query_as::<_, BankAccount>(
        &format!("SELECT {} FROM bank_accounts WHERE enrollment_id = ? AND deleted_at IS NULL ORDER BY institution_name, name", BANK_ACCOUNT_COLS),
    )
    .bind(enrollment_id)
    .fetch_all(pool)
    .await
}

pub async fn soft_delete_enrollment(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE bank_enrollments SET deleted_at = NOW() WHERE id = ? AND user_id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn create_account(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
    enrollment_id: &str,
    provider_account_id: &str,
    name: &str,
    account_type: &str,
    account_subtype: &str,
    institution_name: &str,
    last_four: Option<&str>,
    status: &str,
    provider: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO bank_accounts \
         (id, user_id, enrollment_id, provider_account_id, name, account_type, account_subtype, institution_name, last_four, status, provider) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(user_id)
    .bind(enrollment_id)
    .bind(provider_account_id)
    .bind(name)
    .bind(account_type)
    .bind(account_subtype)
    .bind(institution_name)
    .bind(last_four)
    .bind(status)
    .bind(provider)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_accounts_by_user(
    pool: &MySqlPool,
    user_id: &str,
) -> Result<Vec<BankAccount>, sqlx::Error> {
    sqlx::query_as::<_, BankAccount>(
        &format!("SELECT {} FROM bank_accounts WHERE user_id = ? AND deleted_at IS NULL ORDER BY institution_name, name", BANK_ACCOUNT_COLS),
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn find_account_by_provider_id(
    pool: &MySqlPool,
    provider_account_id: &str,
    user_id: &str,
) -> Result<Option<BankAccount>, sqlx::Error> {
    sqlx::query_as::<_, BankAccount>(
        &format!("SELECT {} FROM bank_accounts WHERE provider_account_id = ? AND user_id = ? AND deleted_at IS NULL", BANK_ACCOUNT_COLS),
    )
    .bind(provider_account_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn soft_delete_account(
    pool: &MySqlPool,
    provider_account_id: &str,
    user_id: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE bank_accounts SET deleted_at = NOW() WHERE provider_account_id = ? AND user_id = ? AND deleted_at IS NULL",
    )
    .bind(provider_account_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn get_subtypes(
    pool: &MySqlPool,
) -> Result<Vec<String>, sqlx::Error> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT name FROM account_subtypes ORDER BY name",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(s,)| s).collect())
}

pub async fn update_account_subtype(
    pool: &MySqlPool,
    provider_account_id: &str,
    user_id: &str,
    subtype: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE bank_accounts SET account_subtype = ? WHERE provider_account_id = ? AND user_id = ? AND deleted_at IS NULL",
    )
    .bind(subtype)
    .bind(provider_account_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn soft_delete_accounts_by_enrollment(
    pool: &MySqlPool,
    enrollment_id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE bank_accounts SET deleted_at = NOW() WHERE enrollment_id = ? AND deleted_at IS NULL")
        .bind(enrollment_id)
        .execute(pool)
        .await?;
    Ok(())
}

// ---- Sync & Transaction functions ----

pub async fn find_account_by_id(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
) -> Result<Option<BankAccount>, sqlx::Error> {
    sqlx::query_as::<_, BankAccount>(
        &format!("SELECT {} FROM bank_accounts WHERE id = ? AND user_id = ? AND deleted_at IS NULL", BANK_ACCOUNT_COLS),
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn find_accounts_by_ids(
    pool: &MySqlPool,
    ids: &[String],
) -> Result<Vec<BankAccount>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let placeholders: Vec<&str> = ids.iter().map(|_| "?").collect();
    let query = format!(
        "SELECT {} FROM bank_accounts WHERE id IN ({}) AND deleted_at IS NULL",
        BANK_ACCOUNT_COLS,
        placeholders.join(",")
    );
    let mut q = sqlx::query_as::<_, BankAccount>(&query);
    for id in ids {
        q = q.bind(id);
    }
    q.fetch_all(pool).await
}

pub async fn set_sync_status(
    pool: &MySqlPool,
    id: &str,
    status: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE bank_accounts SET sync_status = ? WHERE id = ? AND deleted_at IS NULL")
        .bind(status)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_last_synced_at(
    pool: &MySqlPool,
    id: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE bank_accounts SET last_synced_at = NOW() WHERE id = ? AND deleted_at IS NULL")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn reset_stale_sync_status(
    pool: &MySqlPool,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE bank_accounts SET sync_status = 'idle' WHERE sync_status = 'syncing'")
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_account_balance(
    pool: &MySqlPool,
    id: &str,
    balance: &str,
    available_balance: Option<&str>,
    balance_date: Option<chrono::NaiveDateTime>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE bank_accounts SET balance = ?, available_balance = ?, balance_date = ? \
         WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(balance)
    .bind(available_balance)
    .bind(balance_date)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn insert_balance_history(
    pool: &MySqlPool,
    id: &str,
    account_id: &str,
    balance: &str,
    recorded_at: chrono::NaiveDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO balance_history (id, account_id, balance, recorded_at) VALUES (?, ?, ?, ?)",
    )
    .bind(id)
    .bind(account_id)
    .bind(balance)
    .bind(recorded_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn upsert_transaction(
    pool: &MySqlPool,
    id: &str,
    account_id: &str,
    provider_transaction_id: &str,
    amount: &str,
    posted_at: Option<chrono::NaiveDate>,
    transacted_at: Option<chrono::NaiveDate>,
    description: &str,
    payee: Option<&str>,
    memo: Option<&str>,
    status: &str,
    provider: &str,
    category: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO transactions \
         (id, account_id, provider_transaction_id, amount, posted_at, transacted_at, description, payee, memo, status, provider, category) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
         ON DUPLICATE KEY UPDATE \
         amount = VALUES(amount), description = VALUES(description), payee = VALUES(payee), memo = VALUES(memo), category = VALUES(category)",
    )
    .bind(id)
    .bind(account_id)
    .bind(provider_transaction_id)
    .bind(amount)
    .bind(posted_at)
    .bind(transacted_at)
    .bind(description)
    .bind(payee)
    .bind(memo)
    .bind(status)
    .bind(provider)
    .bind(category)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_transactions_by_account(
    pool: &MySqlPool,
    account_id: &str,
    limit: u32,
    offset: u32,
    sort_col: &str,
    sort_order: &str,
    category: Option<&str>,
    date_from: Option<&str>,
    date_to: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<Transaction>, sqlx::Error> {
    // sort_col and sort_order are validated by the caller against a whitelist
    let mut where_clause = "account_id = ? AND deleted_at IS NULL".to_string();
    let mut binds: Vec<String> = vec![account_id.to_string()];

    if let Some(cat) = category {
        where_clause.push_str(" AND category = ?");
        binds.push(cat.to_string());
    }
    if let Some(from) = date_from {
        where_clause.push_str(" AND posted_at >= ?");
        binds.push(from.to_string());
    }
    if let Some(to) = date_to {
        where_clause.push_str(" AND posted_at <= ?");
        binds.push(to.to_string());
    }
    if let Some(s) = search {
        if !s.is_empty() {
            where_clause.push_str(" AND description LIKE ?");
            binds.push(format!("%{}%", s));
        }
    }

    let query = format!(
        "SELECT id, account_id, provider_transaction_id, CAST(amount AS CHAR) as amount, \
         posted_at, transacted_at, description, payee, memo, status, provider, category, created_at \
         FROM transactions WHERE {} ORDER BY {} {}, created_at DESC LIMIT ? OFFSET ?",
        where_clause, sort_col, sort_order,
    );
    let mut q = sqlx::query_as::<_, Transaction>(&query);
    for b in &binds {
        q = q.bind(b);
    }
    q.bind(limit).bind(offset).fetch_all(pool).await
}

pub async fn count_matching_transactions(
    pool: &MySqlPool,
    account_id: &str,
    posted_at: chrono::NaiveDate,
    amount: &str,
    normalized_description: &str,
) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM transactions \
         WHERE account_id = ? AND posted_at = ? AND amount = CAST(? AS DECIMAL(14,2)) \
         AND TRIM(REGEXP_REPLACE(description, '[[:space:]]+', ' ')) = ? AND deleted_at IS NULL",
    )
    .bind(account_id)
    .bind(posted_at)
    .bind(amount)
    .bind(normalized_description)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

pub async fn count_transactions_by_account(
    pool: &MySqlPool,
    account_id: &str,
    category: Option<&str>,
    date_from: Option<&str>,
    date_to: Option<&str>,
    search: Option<&str>,
) -> Result<i64, sqlx::Error> {
    let mut where_clause = "account_id = ? AND deleted_at IS NULL".to_string();
    let mut binds: Vec<String> = vec![account_id.to_string()];

    if let Some(cat) = category {
        where_clause.push_str(" AND category = ?");
        binds.push(cat.to_string());
    }
    if let Some(from) = date_from {
        where_clause.push_str(" AND posted_at >= ?");
        binds.push(from.to_string());
    }
    if let Some(to) = date_to {
        where_clause.push_str(" AND posted_at <= ?");
        binds.push(to.to_string());
    }
    if let Some(s) = search {
        if !s.is_empty() {
            where_clause.push_str(" AND description LIKE ?");
            binds.push(format!("%{}%", s));
        }
    }

    let query = format!("SELECT COUNT(*) FROM transactions WHERE {}", where_clause);
    let mut q = sqlx::query_as::<_, (i64,)>(&query);
    for b in &binds {
        q = q.bind(b);
    }
    let row = q.fetch_one(pool).await?;
    Ok(row.0)
}

pub async fn find_transactions_by_user(
    pool: &MySqlPool,
    user_id: &str,
    limit: u32,
    offset: u32,
    sort_col: &str,
    sort_order: &str,
    category: Option<&str>,
    date_from: Option<&str>,
    date_to: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<crate::models::bank::UserTransaction>, sqlx::Error> {
    // sort_col and sort_order are validated by the caller against a whitelist
    let mut where_clause = "a.user_id = ? AND a.deleted_at IS NULL AND t.deleted_at IS NULL".to_string();
    let mut binds: Vec<String> = vec![user_id.to_string()];

    if let Some(cat) = category {
        where_clause.push_str(" AND t.category = ?");
        binds.push(cat.to_string());
    }
    if let Some(from) = date_from {
        where_clause.push_str(" AND t.posted_at >= ?");
        binds.push(from.to_string());
    }
    if let Some(to) = date_to {
        where_clause.push_str(" AND t.posted_at <= ?");
        binds.push(to.to_string());
    }
    if let Some(s) = search {
        if !s.is_empty() {
            where_clause.push_str(" AND t.description LIKE ?");
            binds.push(format!("%{}%", s));
        }
    }

    let query = format!(
        "SELECT t.id, t.account_id, a.name as account_name, t.provider_transaction_id, \
         CAST(t.amount AS CHAR) as amount, t.posted_at, t.transacted_at, t.description, \
         t.payee, t.memo, t.status, t.provider, t.category, t.created_at \
         FROM transactions t \
         JOIN bank_accounts a ON t.account_id = a.id \
         WHERE {} \
         ORDER BY {} {}, t.created_at DESC LIMIT ? OFFSET ?",
        where_clause, sort_col, sort_order,
    );
    let mut q = sqlx::query_as::<_, crate::models::bank::UserTransaction>(&query);
    for b in &binds {
        q = q.bind(b);
    }
    q.bind(limit).bind(offset).fetch_all(pool).await
}

pub async fn count_transactions_by_user(
    pool: &MySqlPool,
    user_id: &str,
    category: Option<&str>,
    date_from: Option<&str>,
    date_to: Option<&str>,
    search: Option<&str>,
) -> Result<i64, sqlx::Error> {
    let mut where_clause = "a.user_id = ? AND a.deleted_at IS NULL AND t.deleted_at IS NULL".to_string();
    let mut binds: Vec<String> = vec![user_id.to_string()];

    if let Some(cat) = category {
        where_clause.push_str(" AND t.category = ?");
        binds.push(cat.to_string());
    }
    if let Some(from) = date_from {
        where_clause.push_str(" AND t.posted_at >= ?");
        binds.push(from.to_string());
    }
    if let Some(to) = date_to {
        where_clause.push_str(" AND t.posted_at <= ?");
        binds.push(to.to_string());
    }
    if let Some(s) = search {
        if !s.is_empty() {
            where_clause.push_str(" AND t.description LIKE ?");
            binds.push(format!("%{}%", s));
        }
    }

    let query = format!(
        "SELECT COUNT(*) FROM transactions t \
         JOIN bank_accounts a ON t.account_id = a.id \
         WHERE {}",
        where_clause,
    );
    let mut q = sqlx::query_as::<_, (i64,)>(&query);
    for b in &binds {
        q = q.bind(b);
    }
    let row = q.fetch_one(pool).await?;
    Ok(row.0)
}

pub async fn update_transaction_category(
    pool: &MySqlPool,
    id: &str,
    category: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE transactions SET category = ? WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(category)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn soft_delete_transaction(
    pool: &MySqlPool,
    id: &str,
    account_id: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE transactions SET deleted_at = NOW() WHERE id = ? AND account_id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(account_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

// ---- Recurring transactions ----

const RECURRING_COLS: &str = "\
    id, user_id, match_key, description, payee, frequency, \
    CAST(min_amount AS CHAR) as min_amount, \
    CAST(max_amount AS CHAR) as max_amount, \
    CAST(avg_amount AS CHAR) as avg_amount, \
    transaction_count, last_seen, parent_id, 0 as children_count, \
    deleted_at, created_at, updated_at";

pub async fn list_recurring(
    pool: &MySqlPool,
    user_id: &str,
) -> Result<Vec<crate::models::bank::RecurringTransaction>, sqlx::Error> {
    sqlx::query_as::<_, crate::models::bank::RecurringTransaction>(
        "SELECT p.id, p.user_id, p.match_key, p.description, p.payee, p.frequency, \
            CAST(LEAST(p.min_amount, COALESCE(c.c_min, p.min_amount)) AS CHAR) as min_amount, \
            CAST(GREATEST(p.max_amount, COALESCE(c.c_max, p.max_amount)) AS CHAR) as max_amount, \
            CAST((p.avg_amount * p.transaction_count + COALESCE(c.c_sum, 0)) \
                / (p.transaction_count + COALESCE(c.c_cnt, 0)) AS CHAR) as avg_amount, \
            CAST(p.transaction_count + COALESCE(c.c_cnt, 0) AS SIGNED) as transaction_count, \
            GREATEST(p.last_seen, COALESCE(c.c_last, p.last_seen)) as last_seen, \
            p.parent_id, CAST(COALESCE(c.c_num, 0) AS SIGNED) as children_count, \
            p.deleted_at, p.created_at, p.updated_at \
         FROM recurring_transactions p \
         LEFT JOIN ( \
            SELECT parent_id, \
                MIN(min_amount) as c_min, MAX(max_amount) as c_max, \
                SUM(avg_amount * transaction_count) as c_sum, \
                SUM(transaction_count) as c_cnt, MAX(last_seen) as c_last, \
                COUNT(*) as c_num \
            FROM recurring_transactions WHERE parent_id IS NOT NULL AND deleted_at IS NULL \
            GROUP BY parent_id \
         ) c ON c.parent_id = p.id \
         WHERE p.user_id = ? AND p.deleted_at IS NULL AND p.parent_id IS NULL \
         ORDER BY last_seen DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn get_deleted_recurring_keys(
    pool: &MySqlPool,
    user_id: &str,
) -> Result<Vec<String>, sqlx::Error> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT match_key FROM recurring_transactions WHERE user_id = ? AND deleted_at IS NOT NULL \
         UNION \
         SELECT c.match_key FROM recurring_transactions c \
         JOIN recurring_transactions p ON c.parent_id = p.id \
         WHERE c.user_id = ? AND p.deleted_at IS NOT NULL",
    )
    .bind(user_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| r.0).collect())
}

/// Lightweight struct for recurring analysis
#[derive(Debug, sqlx::FromRow)]
pub struct TxnForAnalysis {
    pub description: String,
    pub payee: Option<String>,
    pub amount: String,
    pub posted_at: chrono::NaiveDate,
}

pub async fn fetch_transactions_for_analysis(
    pool: &MySqlPool,
    user_id: &str,
) -> Result<Vec<TxnForAnalysis>, sqlx::Error> {
    sqlx::query_as::<_, TxnForAnalysis>(
        "SELECT t.description, t.payee, CAST(t.amount AS CHAR) as amount, t.posted_at \
         FROM transactions t \
         JOIN bank_accounts a ON t.account_id = a.id \
         WHERE a.user_id = ? AND a.deleted_at IS NULL AND t.deleted_at IS NULL AND t.posted_at IS NOT NULL \
         ORDER BY t.posted_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn upsert_recurring(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
    match_key: &str,
    description: &str,
    payee: Option<&str>,
    frequency: &str,
    min_amount: f64,
    max_amount: f64,
    avg_amount: f64,
    transaction_count: i32,
    last_seen: chrono::NaiveDate,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO recurring_transactions \
         (id, user_id, match_key, description, payee, frequency, min_amount, max_amount, avg_amount, transaction_count, last_seen) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
         ON DUPLICATE KEY UPDATE \
         description = VALUES(description), payee = VALUES(payee), frequency = VALUES(frequency), \
         min_amount = VALUES(min_amount), max_amount = VALUES(max_amount), avg_amount = VALUES(avg_amount), \
         transaction_count = VALUES(transaction_count), last_seen = VALUES(last_seen)",
    )
    .bind(id)
    .bind(user_id)
    .bind(match_key)
    .bind(description)
    .bind(payee)
    .bind(frequency)
    .bind(min_amount)
    .bind(max_amount)
    .bind(avg_amount)
    .bind(transaction_count)
    .bind(last_seen)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn dismiss_recurring(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
) -> Result<bool, sqlx::Error> {
    // Dismiss children first
    sqlx::query(
        "UPDATE recurring_transactions SET deleted_at = NOW() WHERE parent_id = ? AND user_id = ?",
    )
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?;

    let result = sqlx::query(
        "UPDATE recurring_transactions SET deleted_at = NOW() WHERE id = ? AND user_id = ?",
    )
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn merge_recurring(
    pool: &MySqlPool,
    parent_id: &str,
    child_ids: &[String],
    user_id: &str,
) -> Result<u64, sqlx::Error> {
    if child_ids.is_empty() {
        return Ok(0);
    }
    let placeholders: Vec<&str> = child_ids.iter().map(|_| "?").collect();
    let query = format!(
        "UPDATE recurring_transactions SET parent_id = ? \
         WHERE id IN ({}) AND user_id = ? AND deleted_at IS NULL \
         AND parent_id IS NULL AND id != ?",
        placeholders.join(",")
    );
    let mut q = sqlx::query(&query).bind(parent_id);
    for id in child_ids {
        q = q.bind(id);
    }
    q = q.bind(user_id).bind(parent_id);
    let result = q.execute(pool).await?;
    Ok(result.rows_affected())
}

pub async fn unmerge_recurring(
    pool: &MySqlPool,
    child_id: &str,
    user_id: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE recurring_transactions SET parent_id = NULL \
         WHERE id = ? AND user_id = ? AND parent_id IS NOT NULL",
    )
    .bind(child_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_recurring_children(
    pool: &MySqlPool,
    parent_id: &str,
    user_id: &str,
) -> Result<Vec<crate::models::bank::RecurringTransaction>, sqlx::Error> {
    let query = format!(
        "SELECT {} FROM recurring_transactions \
         WHERE parent_id = ? AND user_id = ? AND deleted_at IS NULL",
        RECURRING_COLS,
    );
    sqlx::query_as::<_, crate::models::bank::RecurringTransaction>(&query)
        .bind(parent_id)
        .bind(user_id)
        .fetch_all(pool)
        .await
}

pub async fn get_latest_transaction_date(
    pool: &MySqlPool,
    account_id: &str,
) -> Result<Option<chrono::NaiveDate>, sqlx::Error> {
    let row: (Option<chrono::NaiveDate>,) = sqlx::query_as(
        "SELECT MAX(posted_at) FROM transactions WHERE account_id = ? AND deleted_at IS NULL",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

pub async fn get_spending_by_category(
    pool: &MySqlPool,
    user_id: &str,
    date_from: Option<&str>,
    date_to: Option<&str>,
) -> Result<Vec<CategorySpending>, sqlx::Error> {
    let mut sql = String::from(
        "SELECT t.category, CAST(SUM(t.amount) AS CHAR) as total_amount, COUNT(*) as transaction_count, \
                PERIOD_DIFF(EXTRACT(YEAR_MONTH FROM MAX(t.posted_at)), EXTRACT(YEAR_MONTH FROM MIN(t.posted_at))) + 1 as months \
         FROM transactions t \
         JOIN bank_accounts a ON t.account_id = a.id \
         WHERE a.user_id = ? AND a.deleted_at IS NULL AND t.deleted_at IS NULL \
           AND t.category IS NOT NULL AND t.category LIKE 'Expenses:%' \
           AND t.category != 'Expenses:Credit Card Payment'",
    );
    if date_from.is_some() {
        sql.push_str(" AND t.posted_at >= ?");
    }
    if date_to.is_some() {
        sql.push_str(" AND t.posted_at < ?");
    }
    sql.push_str(" GROUP BY t.category ORDER BY SUM(t.amount) ASC");

    let mut q = sqlx::query_as::<_, CategorySpending>(&sql).bind(user_id);
    if let Some(df) = date_from {
        q = q.bind(df);
    }
    if let Some(dt) = date_to {
        q = q.bind(dt);
    }
    q.fetch_all(pool).await
}

/// Returns (min_date, max_date) of expense transactions for a user, formatted as YYYY-MM-DD.
pub async fn get_expense_date_range(
    pool: &MySqlPool,
    user_id: &str,
    date_from: Option<&str>,
    date_to: Option<&str>,
) -> Result<(Option<String>, Option<String>), sqlx::Error> {
    let mut sql = String::from(
        "SELECT DATE_FORMAT(MIN(t.posted_at), '%Y-%m-%d') as min_date, \
                DATE_FORMAT(MAX(t.posted_at), '%Y-%m-%d') as max_date \
         FROM transactions t \
         JOIN bank_accounts a ON t.account_id = a.id \
         WHERE a.user_id = ? AND a.deleted_at IS NULL AND t.deleted_at IS NULL \
           AND t.category IS NOT NULL AND t.category LIKE 'Expenses:%' \
           AND t.category != 'Expenses:Credit Card Payment'",
    );
    if date_from.is_some() {
        sql.push_str(" AND t.posted_at >= ?");
    }
    if date_to.is_some() {
        sql.push_str(" AND t.posted_at < ?");
    }
    let mut q = sqlx::query_as::<_, (Option<String>, Option<String>)>(&sql).bind(user_id);
    if let Some(df) = date_from {
        q = q.bind(df);
    }
    if let Some(dt) = date_to {
        q = q.bind(dt);
    }
    q.fetch_one(pool).await
}

pub async fn get_monthly_totals(
    pool: &MySqlPool,
    user_id: &str,
) -> Result<Vec<MonthlyTotal>, sqlx::Error> {
    sqlx::query_as::<_, MonthlyTotal>(
        "SELECT DATE_FORMAT(t.posted_at, '%Y-%m') as month, \
            CAST(COALESCE(SUM(CASE WHEN t.amount > 0 THEN t.amount END), 0) AS CHAR) as income, \
            CAST(COALESCE(SUM(CASE WHEN t.amount < 0 THEN t.amount END), 0) AS CHAR) as expenses \
         FROM transactions t \
         JOIN bank_accounts a ON t.account_id = a.id \
         WHERE a.user_id = ? AND a.deleted_at IS NULL AND t.deleted_at IS NULL \
           AND t.posted_at >= DATE_FORMAT(DATE_SUB(CURDATE(), INTERVAL 11 MONTH), '%Y-%m-01') \
           AND (t.category IS NULL OR t.category NOT IN ('Expenses:Credit Card Payment', 'Income:Credit Card Payment')) \
         GROUP BY DATE_FORMAT(t.posted_at, '%Y-%m') \
         ORDER BY month ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}
