use sqlx::MySqlPool;

use crate::models::budget::Budget;

pub async fn list_budgets(
    pool: &MySqlPool,
    user_id: &str,
) -> Result<Vec<Budget>, sqlx::Error> {
    sqlx::query_as::<_, Budget>(
        "SELECT id, user_id, category, CAST(amount AS CHAR) as amount, created_at, updated_at \
         FROM budgets WHERE user_id = ? ORDER BY category",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn create_budget(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
    category: &str,
    amount: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO budgets (id, user_id, category, amount) VALUES (?, ?, ?, ?)",
    )
    .bind(id)
    .bind(user_id)
    .bind(category)
    .bind(amount)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_budget_by_id(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
) -> Result<Option<Budget>, sqlx::Error> {
    sqlx::query_as::<_, Budget>(
        "SELECT id, user_id, category, CAST(amount AS CHAR) as amount, created_at, updated_at \
         FROM budgets WHERE id = ? AND user_id = ?",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}

pub async fn update_budget(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
    amount: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE budgets SET amount = ? WHERE id = ? AND user_id = ?",
    )
    .bind(amount)
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn delete_budget(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM budgets WHERE id = ? AND user_id = ?",
    )
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
