use serde::Deserialize;

// ---- RentCast (property valuation) ----

#[derive(Debug, Deserialize)]
pub struct RentcastResponse {
    pub price: Option<f64>,
    #[serde(rename = "priceRangeLow")]
    pub price_range_low: Option<f64>,
    #[serde(rename = "priceRangeHigh")]
    pub price_range_high: Option<f64>,
}

pub async fn get_property_value(
    api_key: &str,
    address: &str,
    city: &str,
    state: &str,
    zip: &str,
) -> anyhow::Result<RentcastResponse> {
    let full_address = format!("{}, {}, {} {}", address, city, state, zip);
    let client = reqwest::Client::new();
    let resp = client
        .get("https://api.rentcast.io/v1/avm/value")
        .query(&[("address", &full_address)])
        .header("X-Api-Key", api_key)
        .send()
        .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("RentCast API error ({}): {}", status, body);
    }

    Ok(resp.json::<RentcastResponse>().await?)
}

// ---- NHTSA VIN Decode (free, no key) ----

#[derive(Debug, Deserialize)]
pub struct NhtsaResponse {
    #[serde(rename = "Results")]
    pub results: Vec<NhtsaResult>,
}

#[derive(Debug, Deserialize)]
pub struct NhtsaResult {
    #[serde(rename = "ModelYear")]
    pub model_year: Option<String>,
    #[serde(rename = "Make")]
    pub make: Option<String>,
    #[serde(rename = "Model")]
    pub model: Option<String>,
    #[serde(rename = "Trim")]
    pub trim: Option<String>,
}

pub async fn decode_vin(vin: &str) -> anyhow::Result<NhtsaResult> {
    let url = format!(
        "https://vpic.nhtsa.dot.gov/api/vehicles/DecodeVinValues/{}?format=json",
        vin
    );
    let client = reqwest::Client::new();
    let resp = client.get(&url).send().await?;

    if !resp.status().is_success() {
        anyhow::bail!("NHTSA API error: {}", resp.status());
    }

    let data = resp.json::<NhtsaResponse>().await?;
    data.results
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("No results from NHTSA"))
}

// ---- RapidAPI Vehicle Market Value (DominoNet) ----

#[derive(Debug, Deserialize)]
pub struct VehicleMarketPrices {
    #[serde(default)]
    pub above: Option<f64>,
    #[serde(default)]
    pub average: Option<f64>,
    #[serde(default)]
    pub below: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct VehicleValueResponse {
    #[serde(default)]
    pub average_market_price: Option<f64>,
    #[serde(default)]
    pub market_prices: Option<VehicleMarketPrices>,
}

impl VehicleValueResponse {
    pub fn value(&self) -> Option<f64> {
        self.average_market_price
            .or_else(|| self.market_prices.as_ref().and_then(|p| p.average))
    }

    pub fn low(&self) -> Option<f64> {
        self.market_prices.as_ref().and_then(|p| p.below)
    }

    pub fn high(&self) -> Option<f64> {
        self.market_prices.as_ref().and_then(|p| p.above)
    }
}

pub async fn get_vehicle_value(
    api_key: &str,
    api_host: &str,
    vin: Option<&str>,
    _year: Option<i32>,
    _make: Option<&str>,
    _model: Option<&str>,
    mileage: Option<i32>,
) -> anyhow::Result<VehicleValueResponse> {
    let vin = vin.ok_or_else(|| anyhow::anyhow!("VIN is required for vehicle valuation"))?;

    let client = reqwest::Client::new();
    let url = format!("https://{}/vmv", api_host);

    let mut req = client
        .get(&url)
        .header("X-RapidAPI-Key", api_key)
        .header("X-RapidAPI-Host", api_host)
        .query(&[("vin", vin)]);

    if let Some(mileage) = mileage {
        req = req.query(&[("mileage", &mileage.to_string())]);
    }

    let resp = req.send().await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("Vehicle value API error ({}): {}", status, body);
    }

    Ok(resp.json::<VehicleValueResponse>().await?)
}
