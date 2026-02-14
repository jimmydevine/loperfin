use serde::Serialize;

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct Asset {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub asset_type: String,

    // Property fields
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip: Option<String>,

    // Automobile fields
    pub vin: Option<String>,
    pub year: Option<i32>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub trim_level: Option<String>,
    pub mileage: Option<i32>,

    // Valuation (DECIMAL cast to CHAR in query)
    pub current_value: Option<String>,
    pub value_low: Option<String>,
    pub value_high: Option<String>,
    pub last_valued_at: Option<chrono::NaiveDateTime>,

    #[serde(skip_serializing)]
    pub deleted_at: Option<chrono::NaiveDateTime>,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}
