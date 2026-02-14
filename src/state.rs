use sqlx::MySqlPool;

use crate::config::AppConfig;
use crate::plaid::PlaidClient;
use crate::simplefin::SimplefinClient;
use crate::teller::TellerClient;

#[derive(Clone)]
pub struct AppState {
    pub db: MySqlPool,
    pub config: AppConfig,
    pub teller: Option<TellerClient>,
    pub plaid: Option<PlaidClient>,
    pub simplefin: Option<SimplefinClient>,
}
