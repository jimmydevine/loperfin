use serde::Serialize;

#[derive(Debug, sqlx::FromRow, Serialize)]
#[allow(dead_code)]
pub struct User {
    pub id: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub name: String,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
    #[serde(skip_serializing)]
    pub reset_token: Option<String>,
    #[serde(skip_serializing)]
    pub reset_token_expiry: Option<chrono::NaiveDateTime>,
    pub theme: String,
}
