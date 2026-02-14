use serde::Deserialize;

use crate::config::PlaidConfig;

#[derive(Clone)]
pub struct PlaidClient {
    client: reqwest::Client,
    base_url: String,
    client_id: String,
    secret: String,
}

#[derive(Debug, Deserialize)]
struct LinkTokenResponse {
    link_token: String,
}

#[derive(Debug, Deserialize)]
struct ExchangeResponse {
    access_token: String,
    item_id: String,
}

#[derive(Debug, Deserialize)]
pub struct PlaidAccountsResponse {
    pub accounts: Vec<PlaidApiAccount>,
    pub item: PlaidItem,
}

#[derive(Debug, Deserialize)]
pub struct PlaidApiAccount {
    pub account_id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: String,
    pub subtype: Option<String>,
    pub mask: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PlaidItem {
    pub item_id: String,
    pub institution_id: Option<String>,
}

impl PlaidClient {
    pub fn new(config: &PlaidConfig) -> Self {
        let base_url = match config.environment.as_str() {
            "production" => "https://production.plaid.com".to_string(),
            _ => "https://sandbox.plaid.com".to_string(),
        };

        PlaidClient {
            client: reqwest::Client::new(),
            base_url,
            client_id: config.client_id.clone(),
            secret: config.secret.clone(),
        }
    }

    pub async fn create_link_token(
        &self,
        user_id: &str,
    ) -> Result<String, reqwest::Error> {
        let resp: LinkTokenResponse = self
            .client
            .post(format!("{}/link/token/create", self.base_url))
            .json(&serde_json::json!({
                "client_id": self.client_id,
                "secret": self.secret,
                "user": { "client_user_id": user_id },
                "client_name": "Loperfin",
                "products": ["transactions"],
                "country_codes": ["US"],
                "language": "en",
            }))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        Ok(resp.link_token)
    }

    pub async fn exchange_public_token(
        &self,
        public_token: &str,
    ) -> Result<(String, String), reqwest::Error> {
        let resp: ExchangeResponse = self
            .client
            .post(format!("{}/item/public_token/exchange", self.base_url))
            .json(&serde_json::json!({
                "client_id": self.client_id,
                "secret": self.secret,
                "public_token": public_token,
            }))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        Ok((resp.access_token, resp.item_id))
    }

    pub async fn list_accounts(
        &self,
        access_token: &str,
    ) -> Result<PlaidAccountsResponse, reqwest::Error> {
        self.client
            .post(format!("{}/accounts/get", self.base_url))
            .json(&serde_json::json!({
                "client_id": self.client_id,
                "secret": self.secret,
                "access_token": access_token,
            }))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }

    pub async fn remove_item(
        &self,
        access_token: &str,
    ) -> Result<(), reqwest::Error> {
        self.client
            .post(format!("{}/item/remove", self.base_url))
            .json(&serde_json::json!({
                "client_id": self.client_id,
                "secret": self.secret,
                "access_token": access_token,
            }))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}
