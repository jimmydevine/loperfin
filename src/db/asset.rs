use sqlx::MySqlPool;

use crate::models::asset::Asset;

const ASSET_COLS: &str = "\
    id, user_id, name, asset_type, \
    address, city, state, zip, \
    vin, year, make, model, trim_level, mileage, \
    CAST(current_value AS CHAR) as current_value, \
    CAST(value_low AS CHAR) as value_low, \
    CAST(value_high AS CHAR) as value_high, \
    last_valued_at, deleted_at, created_at, updated_at";

pub async fn create_asset(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
    name: &str,
    asset_type: &str,
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    zip: Option<&str>,
    vin: Option<&str>,
    year: Option<i32>,
    make: Option<&str>,
    model: Option<&str>,
    trim_level: Option<&str>,
    mileage: Option<i32>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO assets (id, user_id, name, asset_type, address, city, state, zip, \
         vin, year, make, model, trim_level, mileage) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(user_id)
    .bind(name)
    .bind(asset_type)
    .bind(address)
    .bind(city)
    .bind(state)
    .bind(zip)
    .bind(vin)
    .bind(year)
    .bind(make)
    .bind(model)
    .bind(trim_level)
    .bind(mileage)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_assets_by_user(
    pool: &MySqlPool,
    user_id: &str,
) -> Result<Vec<Asset>, sqlx::Error> {
    let sql = format!(
        "SELECT {} FROM assets WHERE user_id = ? AND deleted_at IS NULL ORDER BY name",
        ASSET_COLS
    );
    sqlx::query_as::<_, Asset>(&sql)
        .bind(user_id)
        .fetch_all(pool)
        .await
}

pub async fn find_asset_by_id(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
) -> Result<Option<Asset>, sqlx::Error> {
    let sql = format!(
        "SELECT {} FROM assets WHERE id = ? AND user_id = ? AND deleted_at IS NULL",
        ASSET_COLS
    );
    sqlx::query_as::<_, Asset>(&sql)
        .bind(id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn update_asset_value(
    pool: &MySqlPool,
    id: &str,
    current_value: &str,
    value_low: Option<&str>,
    value_high: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE assets SET current_value = ?, value_low = ?, value_high = ?, \
         last_valued_at = NOW() WHERE id = ? AND deleted_at IS NULL",
    )
    .bind(current_value)
    .bind(value_low)
    .bind(value_high)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn insert_asset_history(
    pool: &MySqlPool,
    id: &str,
    asset_id: &str,
    value: &str,
    value_low: Option<&str>,
    value_high: Option<&str>,
    recorded_at: chrono::NaiveDateTime,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO asset_history (id, asset_id, value, value_low, value_high, recorded_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(asset_id)
    .bind(value)
    .bind(value_low)
    .bind(value_high)
    .bind(recorded_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn soft_delete_asset(
    pool: &MySqlPool,
    id: &str,
    user_id: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE assets SET deleted_at = NOW() WHERE id = ? AND user_id = ? AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
