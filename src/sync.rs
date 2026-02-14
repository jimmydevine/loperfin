use std::collections::HashMap;

use sqlx::MySqlPool;

use crate::categorize;
use crate::config::AppConfig;
use crate::db;
use crate::models::bank::BankAccount;
use crate::simplefin::SimplefinClient;

pub async fn sync_simplefin_accounts(
    pool: &MySqlPool,
    simplefin: &SimplefinClient,
    config: &AppConfig,
    account_ids: &[String],
) -> anyhow::Result<()> {
    let access_url = &config
        .simplefin
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("SimpleFIN config missing"))?
        .access_url;

    let accounts = db::bank::find_accounts_by_ids(pool, account_ids).await?;
    if accounts.is_empty() {
        return Ok(());
    }

    // Compute oldest start_date based on last transaction date per account
    let three_years_ago = chrono::Utc::now() - chrono::Duration::days(3 * 365);
    let mut oldest_start = chrono::Utc::now().timestamp();
    for a in &accounts {
        let ts = match db::bank::get_latest_transaction_date(pool, &a.id).await? {
            Some(date) => date
                .and_hms_opt(0, 0, 0)
                .unwrap()
                .and_utc()
                .timestamp(),
            None => three_years_ago.timestamp(),
        };
        if ts < oldest_start {
            oldest_start = ts;
        }
    }

    // ONE API call to SimpleFIN
    tracing::info!(
        "Fetching SimpleFIN transactions from {} for {} account(s)",
        chrono::DateTime::from_timestamp(oldest_start, 0)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default(),
        accounts.len()
    );

    let account_set = simplefin.fetch_transactions(access_url, oldest_start).await?;

    // Map SimpleFIN account ID → internal BankAccount
    let provider_to_internal: HashMap<&str, &BankAccount> = accounts
        .iter()
        .map(|a| (a.provider_account_id.as_str(), a))
        .collect();

    // Distribute transactions to the correct accounts
    for sfin_account in &account_set.accounts {
        let internal_account = match provider_to_internal.get(sfin_account.id.as_str()) {
            Some(a) => a,
            None => continue,
        };

        tracing::info!(
            "Syncing {} transactions for account {} ({})",
            sfin_account.transactions.len(),
            internal_account.name,
            internal_account.id
        );

        for txn in &sfin_account.transactions {
            let id = uuid::Uuid::new_v4().to_string();
            let posted_at = if txn.posted > 0 {
                chrono::DateTime::from_timestamp(txn.posted, 0).map(|d| d.date_naive())
            } else {
                None
            };
            let transacted_at = txn
                .transacted_at
                .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
                .map(|d| d.date_naive());

            let amt: f64 = txn.amount.parse().unwrap_or(0.0);
            let category = categorize::categorize_transaction(
                &txn.description,
                txn.payee.as_deref(),
                amt,
            );

            db::bank::upsert_transaction(
                pool,
                &id,
                &internal_account.id,
                &txn.id,
                &txn.amount,
                posted_at,
                transacted_at,
                &txn.description,
                txn.payee.as_deref(),
                txn.memo.as_deref(),
                if txn.posted > 0 { "posted" } else { "pending" },
                "simplefin",
                Some(&category),
            )
            .await?;
        }

        // Update balance on the account
        let balance_date = chrono::DateTime::from_timestamp(sfin_account.balance_date, 0)
            .map(|d| d.naive_utc());
        db::bank::update_account_balance(
            pool,
            &internal_account.id,
            &sfin_account.balance,
            sfin_account.available_balance.as_deref(),
            balance_date,
        )
        .await?;

        // Record balance history
        let history_id = uuid::Uuid::new_v4().to_string();
        let recorded_at = balance_date.unwrap_or_else(|| chrono::Utc::now().naive_utc());
        db::bank::insert_balance_history(
            pool,
            &history_id,
            &internal_account.id,
            &sfin_account.balance,
            recorded_at,
        )
        .await?;

        db::bank::set_sync_status(pool, &internal_account.id, "idle").await?;
        db::bank::update_last_synced_at(pool, &internal_account.id).await?;
    }

    // Mark any requested accounts not found in the API response as error
    let returned_ids: std::collections::HashSet<&str> = account_set
        .accounts
        .iter()
        .map(|a| a.id.as_str())
        .collect();
    for acct in &accounts {
        if !returned_ids.contains(acct.provider_account_id.as_str()) {
            tracing::warn!(
                "Account {} ({}) not found in SimpleFIN response",
                acct.name,
                acct.provider_account_id
            );
            db::bank::set_sync_status(pool, &acct.id, "error").await?;
        }
    }

    Ok(())
}
