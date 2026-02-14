use serde::Deserialize;

#[derive(Clone)]
pub struct SimplefinClient {
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
pub struct SimplefinAccountSet {
    pub accounts: Vec<SimplefinAccount>,
    #[serde(default)]
    pub errors: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SimplefinAccount {
    pub id: String,
    pub name: String,
    pub currency: String,
    pub balance: String,
    #[serde(rename = "available-balance")]
    pub available_balance: Option<String>,
    #[serde(rename = "balance-date")]
    pub balance_date: i64,
    pub org: SimplefinOrg,
    #[serde(default)]
    pub transactions: Vec<SimplefinTransaction>,
}

#[derive(Debug, Deserialize)]
pub struct SimplefinTransaction {
    pub id: String,
    pub posted: i64,
    pub amount: String,
    pub description: String,
    pub payee: Option<String>,
    pub memo: Option<String>,
    pub transacted_at: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct SimplefinOrg {
    pub name: Option<String>,
    pub domain: Option<String>,
}

impl SimplefinOrg {
    pub fn display_name(&self) -> &str {
        self.name
            .as_deref()
            .or(self.domain.as_deref())
            .unwrap_or("Unknown Institution")
    }
}

impl SimplefinClient {
    pub fn new() -> Self {
        SimplefinClient {
            client: reqwest::Client::new(),
        }
    }

    /// Fetch accounts from the SimpleFIN Bridge using the access URL.
    /// The access URL contains Basic Auth credentials in the URL itself.
    pub async fn list_accounts(&self, access_url: &str) -> anyhow::Result<SimplefinAccountSet> {
        let parsed = reqwest::Url::parse(access_url)?;

        let username = parsed.username().to_string();
        let password = parsed.password().unwrap_or("").to_string();

        // Rebuild URL without credentials
        let mut base = parsed.clone();
        base.set_username("").ok();
        base.set_password(None).ok();

        let base_str = base.as_str().trim_end_matches('/');
        let accounts_url = format!("{}/accounts?balances-only=1", base_str);

        let resp = self
            .client
            .get(&accounts_url)
            .basic_auth(&username, Some(&password))
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("SimpleFIN accounts request failed ({}): {}", status, body);
        }

        let account_set: SimplefinAccountSet = resp.json().await?;
        Ok(account_set)
    }

    /// Fetch accounts with transactions from the given start date.
    pub async fn fetch_transactions(
        &self,
        access_url: &str,
        start_date: i64,
    ) -> anyhow::Result<SimplefinAccountSet> {
        let parsed = reqwest::Url::parse(access_url)?;

        let username = parsed.username().to_string();
        let password = parsed.password().unwrap_or("").to_string();

        let mut base = parsed.clone();
        base.set_username("").ok();
        base.set_password(None).ok();

        let base_str = base.as_str().trim_end_matches('/');
        let url = format!("{}/accounts?start-date={}", base_str, start_date);

        let resp = self
            .client
            .get(&url)
            .basic_auth(&username, Some(&password))
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("SimpleFIN transactions request failed ({}): {}", status, body);
        }

        let account_set: SimplefinAccountSet = resp.json().await?;
        Ok(account_set)
    }
}
