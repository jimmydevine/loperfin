use serde::Serialize;

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct Budget {
    pub id: String,
    pub user_id: String,
    pub category: String,
    pub amount: String,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}
