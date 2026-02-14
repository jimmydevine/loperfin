use reqwest::Identity;

use crate::config::TellerConfig;
use crate::models::bank::TellerApiAccount;

const TELLER_API_BASE: &str = "https://api.teller.io";

#[derive(Clone)]
pub struct TellerClient {
    client: reqwest::Client,
}

impl TellerClient {
    pub fn new(config: &TellerConfig) -> anyhow::Result<Self> {
        let cert_pem = std::fs::read(&config.certificate_path)?;
        let key_pem = std::fs::read(&config.private_key_path)?;

        // reqwest Identity::from_pem expects combined cert + key PEM
        let mut combined = cert_pem;
        combined.push(b'\n');
        combined.extend_from_slice(&key_pem);

        let identity = Identity::from_pem(&combined)?;

        let client = reqwest::Client::builder()
            .identity(identity)
            .build()?;

        Ok(TellerClient { client })
    }

    pub async fn list_accounts(
        &self,
        access_token: &str,
    ) -> Result<Vec<TellerApiAccount>, reqwest::Error> {
        self.client
            .get(format!("{}/accounts", TELLER_API_BASE))
            .basic_auth(access_token, Some(""))
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<TellerApiAccount>>()
            .await
    }

    pub async fn delete_account(
        &self,
        access_token: &str,
        account_id: &str,
    ) -> Result<(), reqwest::Error> {
        self.client
            .delete(format!("{}/accounts/{}", TELLER_API_BASE, account_id))
            .basic_auth(access_token, Some(""))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}
