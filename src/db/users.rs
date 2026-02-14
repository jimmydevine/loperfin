use sqlx::MySqlPool;

use crate::models::user::User;

pub async fn find_by_id(pool: &MySqlPool, id: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn find_by_email(pool: &MySqlPool, email: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(pool)
        .await
}

pub async fn create(
    pool: &MySqlPool,
    id: &str,
    email: &str,
    password_hash: &str,
    name: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO users (id, email, password_hash, name) VALUES (?, ?, ?, ?)")
        .bind(id)
        .bind(email)
        .bind(password_hash)
        .bind(name)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_profile(
    pool: &MySqlPool,
    id: &str,
    name: &str,
    email: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET name = ?, email = ? WHERE id = ?")
        .bind(name)
        .bind(email)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_password(
    pool: &MySqlPool,
    id: &str,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(password_hash)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_theme(
    pool: &MySqlPool,
    id: &str,
    theme: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET theme = ? WHERE id = ?")
        .bind(theme)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn set_reset_token(
    pool: &MySqlPool,
    email: &str,
    token: &str,
    expiry: chrono::NaiveDateTime,
) -> Result<bool, sqlx::Error> {
    let result =
        sqlx::query("UPDATE users SET reset_token = ?, reset_token_expiry = ? WHERE email = ?")
            .bind(token)
            .bind(expiry)
            .bind(email)
            .execute(pool)
            .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn reset_password(
    pool: &MySqlPool,
    email: &str,
    token: &str,
    new_password_hash: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE users SET password_hash = ?, reset_token = NULL, reset_token_expiry = NULL \
         WHERE email = ? AND reset_token = ? AND reset_token_expiry > NOW()",
    )
    .bind(new_password_hash)
    .bind(email)
    .bind(token)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
