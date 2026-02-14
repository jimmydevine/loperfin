use std::io::{self, Write};

use sqlx::mysql::MySqlPoolOptions;

use std::collections::HashSet;

use loperfin::config;
use loperfin::config::AppConfig;
use loperfin::plaid::PlaidClient;
use loperfin::simplefin::SimplefinClient;
use loperfin::teller::TellerClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (config, config_path) = config::load_config()?;
    println!("Using config: {}", config_path);

    let pool = MySqlPoolOptions::new()
        .max_connections(2)
        .connect(&config.database.url)
        .await?;
    println!("Connected to database.");

    let teller_client = match config.teller.as_ref() {
        Some(cfg) => match TellerClient::new(cfg) {
            Ok(client) => {
                println!("Teller client: ready");
                Some(client)
            }
            Err(e) => {
                println!("Teller client: unavailable ({})", e);
                None
            }
        },
        None => None,
    };
    let plaid_client = config.plaid.as_ref().map(|cfg| {
        println!("Plaid client: ready");
        PlaidClient::new(cfg)
    });
    let simplefin_client = config.simplefin.as_ref().map(|_| {
        println!("SimpleFIN client: ready");
        SimplefinClient::new()
    });
    println!();

    loop {
        println!("=== bankutil ===");
        println!("1) List enrollments (database)");
        println!("2) List accounts (database)");
        println!("3) Verify accounts with provider API");
        println!("4) Reconcile: mark stale enrollments as deleted");
        println!("5) Sync SimpleFIN accounts");
        println!("6) Categorize uncategorized transactions");
        println!("7) Quit");
        print!("\nSelect an option: ");

        let choice = read_line()?;

        match choice.trim() {
            "1" => list_enrollments(&pool).await?,
            "2" => list_accounts_db(&pool).await?,
            "3" => {
                verify_with_api(
                    &pool,
                    teller_client.as_ref(),
                    plaid_client.as_ref(),
                    simplefin_client.as_ref(),
                )
                .await?
            }
            "4" => {
                reconcile(
                    &pool,
                    teller_client.as_ref(),
                    plaid_client.as_ref(),
                    simplefin_client.as_ref(),
                )
                .await?
            }
            "5" => {
                sync_simplefin(&pool, simplefin_client.as_ref(), &config).await?
            }
            "6" => categorize_uncategorized(&pool).await?,
            "7" | "q" => {
                println!("Bye.");
                break;
            }
            _ => println!("Invalid option.\n"),
        }
    }

    Ok(())
}

fn read_line() -> io::Result<String> {
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input)
}

// ----- Option 1: List enrollments -----

async fn list_enrollments(pool: &sqlx::MySqlPool) -> anyhow::Result<()> {
    print!("Include deleted? (y/N): ");
    let include_deleted = read_line()?.trim().to_lowercase() == "y";

    let query = if include_deleted {
        "SELECT id, user_id, enrollment_id, institution_name, provider, item_id, created_at, deleted_at \
         FROM bank_enrollments ORDER BY provider, created_at"
    } else {
        "SELECT id, user_id, enrollment_id, institution_name, provider, item_id, created_at, deleted_at \
         FROM bank_enrollments WHERE deleted_at IS NULL ORDER BY provider, created_at"
    };

    let rows = sqlx::query_as::<_, EnrollmentRow>(query)
        .fetch_all(pool)
        .await?;

    if rows.is_empty() {
        println!("\nNo enrollments found.\n");
        return Ok(());
    }

    println!("\n{:-<100}", "");
    if include_deleted {
        println!(
            "{:<8} {:<24} {:<20} {:<26} {:<20} {}",
            "Provider", "Institution", "Enrollment ID", "Item ID", "Created", "Deleted"
        );
    } else {
        println!(
            "{:<8} {:<24} {:<20} {:<26} {}",
            "Provider", "Institution", "Enrollment ID", "Item ID", "Created"
        );
    }
    println!("{:-<100}", "");

    for row in &rows {
        if include_deleted {
            println!(
                "{:<8} {:<24} {:<20} {:<26} {:<20} {}",
                row.provider,
                truncate(&row.institution_name, 22),
                truncate(&row.enrollment_id, 18),
                row.item_id.as_deref().unwrap_or("-"),
                row.created_at,
                row.deleted_at.map(|d| d.to_string()).unwrap_or_else(|| "active".to_string()),
            );
        } else {
            println!(
                "{:<8} {:<24} {:<20} {:<26} {}",
                row.provider,
                truncate(&row.institution_name, 22),
                truncate(&row.enrollment_id, 18),
                row.item_id.as_deref().unwrap_or("-"),
                row.created_at,
            );
        }
    }

    println!("{:-<100}", "");
    println!("{} enrollment(s)\n", rows.len());

    Ok(())
}

// ----- Option 2: List accounts from database -----

async fn list_accounts_db(pool: &sqlx::MySqlPool) -> anyhow::Result<()> {
    print!("Include deleted? (y/N): ");
    let include_deleted = read_line()?.trim().to_lowercase() == "y";

    let query = if include_deleted {
        "SELECT provider_account_id, name, account_type, account_subtype, institution_name, \
         last_four, status, provider, created_at, deleted_at \
         FROM bank_accounts ORDER BY institution_name, name"
    } else {
        "SELECT provider_account_id, name, account_type, account_subtype, institution_name, \
         last_four, status, provider, created_at, deleted_at \
         FROM bank_accounts WHERE deleted_at IS NULL ORDER BY institution_name, name"
    };

    let rows = sqlx::query_as::<_, AccountRow>(query)
        .fetch_all(pool)
        .await?;

    if rows.is_empty() {
        println!("\nNo accounts found.\n");
        return Ok(());
    }

    println!("\n{:-<100}", "");
    println!(
        "{:<8} {:<22} {:<22} {:<16} {:<8} {}",
        "Provider", "Institution", "Name", "Type", "Last4", if include_deleted { "Deleted" } else { "Status" }
    );
    println!("{:-<100}", "");

    for row in &rows {
        let last_col = if include_deleted {
            row.deleted_at.map(|d| d.to_string()).unwrap_or_else(|| "active".to_string())
        } else {
            row.status.clone()
        };
        println!(
            "{:<8} {:<22} {:<22} {:<16} {:<8} {}",
            row.provider,
            truncate(&row.institution_name, 20),
            truncate(&row.name, 20),
            format!("{}/{}", row.account_type, truncate(&row.account_subtype, 8)),
            row.last_four.as_deref().unwrap_or("-"),
            last_col,
        );
    }

    println!("{:-<100}", "");
    println!("{} account(s)\n", rows.len());

    Ok(())
}

// ----- Option 3: Verify with provider API -----

async fn verify_with_api(
    pool: &sqlx::MySqlPool,
    teller: Option<&TellerClient>,
    plaid: Option<&PlaidClient>,
    simplefin: Option<&SimplefinClient>,
) -> anyhow::Result<()> {
    let mut providers: Vec<&str> = Vec::new();
    if teller.is_some() {
        providers.push("teller");
    }
    if plaid.is_some() {
        providers.push("plaid");
    }
    if simplefin.is_some() {
        providers.push("simplefin");
    }

    if providers.is_empty() {
        println!("\nNo providers configured.\n");
        return Ok(());
    }

    println!("\nAvailable providers:");
    for (i, p) in providers.iter().enumerate() {
        println!("  {}) {}", i + 1, p);
    }
    print!("Select provider: ");

    let choice = read_line()?;
    let idx: usize = match choice.trim().parse::<usize>() {
        Ok(n) if n >= 1 && n <= providers.len() => n - 1,
        _ => {
            println!("Invalid selection.\n");
            return Ok(());
        }
    };

    let provider = providers[idx];

    print!("Include deleted enrollments? (y/N): ");
    let include_deleted = read_line()?.trim().to_lowercase() == "y";

    let query = if include_deleted {
        "SELECT id, enrollment_id, access_token, institution_name, provider, item_id, deleted_at \
         FROM bank_enrollments WHERE provider = ? ORDER BY created_at"
    } else {
        "SELECT id, enrollment_id, access_token, institution_name, provider, item_id, deleted_at \
         FROM bank_enrollments WHERE provider = ? AND deleted_at IS NULL ORDER BY created_at"
    };

    let enrollments = sqlx::query_as::<_, EnrollmentWithToken>(query)
        .bind(provider)
        .fetch_all(pool)
        .await?;

    if enrollments.is_empty() {
        println!("\nNo {} enrollments found.\n", provider);
        return Ok(());
    }

    println!(
        "\nFound {} {} enrollment(s). Querying provider API...\n",
        enrollments.len(),
        provider
    );

    for enrollment in &enrollments {
        let deleted_marker = if enrollment.deleted_at.is_some() { " [DELETED]" } else { "" };
        println!(
            "--- {} (enrollment: {}){} ---",
            enrollment.institution_name,
            truncate(&enrollment.enrollment_id, 24),
            deleted_marker,
        );

        match provider {
            "teller" => {
                let client = teller.unwrap();
                match client.list_accounts(&enrollment.access_token).await {
                    Ok(accounts) => {
                        if accounts.is_empty() {
                            println!("  (no accounts returned by API)");
                        }
                        for acct in &accounts {
                            println!(
                                "  {} | {} / {} | last4: {} | status: {}",
                                acct.name,
                                acct.account_type,
                                acct.subtype,
                                acct.last_four.as_deref().unwrap_or("-"),
                                acct.status,
                            );
                            println!("    id: {}", acct.id);
                        }
                    }
                    Err(e) => println!("  API ERROR: {}", e),
                }
            }
            "plaid" => {
                let client = plaid.unwrap();
                match client.list_accounts(&enrollment.access_token).await {
                    Ok(resp) => {
                        if resp.accounts.is_empty() {
                            println!("  (no accounts returned by API)");
                        }
                        for acct in &resp.accounts {
                            println!(
                                "  {} | {} / {} | mask: {}",
                                acct.name,
                                acct.account_type,
                                acct.subtype.as_deref().unwrap_or("-"),
                                acct.mask.as_deref().unwrap_or("-"),
                            );
                            println!("    id: {}", acct.account_id);
                        }
                        println!("  item_id: {}", resp.item.item_id);
                    }
                    Err(e) => println!("  API ERROR: {} (item may have been revoked)", e),
                }
            }
            "simplefin" => {
                let client = simplefin.unwrap();
                match client.list_accounts(&enrollment.access_token).await {
                    Ok(account_set) => {
                        if account_set.accounts.is_empty() {
                            println!("  (no accounts returned by API)");
                        }
                        for acct in &account_set.accounts {
                            println!(
                                "  {} | {} | balance: {} {} | org: {}",
                                acct.name,
                                acct.id,
                                acct.balance,
                                acct.currency,
                                acct.org.display_name(),
                            );
                        }
                        if !account_set.errors.is_empty() {
                            for err in &account_set.errors {
                                println!("  WARNING: {}", err);
                            }
                        }
                    }
                    Err(e) => println!("  API ERROR: {}", e),
                }
            }
            _ => {}
        }
        println!();
    }

    Ok(())
}

// ----- Option 4: Reconcile stale enrollments -----

async fn reconcile(
    pool: &sqlx::MySqlPool,
    teller: Option<&TellerClient>,
    plaid: Option<&PlaidClient>,
    simplefin: Option<&SimplefinClient>,
) -> anyhow::Result<()> {
    let enrollments = sqlx::query_as::<_, EnrollmentWithToken>(
        "SELECT id, enrollment_id, access_token, institution_name, provider, item_id, deleted_at \
         FROM bank_enrollments WHERE deleted_at IS NULL ORDER BY provider, created_at",
    )
    .fetch_all(pool)
    .await?;

    if enrollments.is_empty() {
        println!("\nNo active enrollments to check.\n");
        return Ok(());
    }

    println!(
        "\nChecking {} active enrollment(s) against provider APIs...\n",
        enrollments.len()
    );

    let mut stale: Vec<&EnrollmentWithToken> = Vec::new();

    for enrollment in &enrollments {
        print!(
            "  {} ({})... ",
            enrollment.institution_name, enrollment.provider
        );
        io::stdout().flush()?;

        let is_stale = match enrollment.provider.as_str() {
            "teller" => match teller {
                Some(client) => client
                    .list_accounts(&enrollment.access_token)
                    .await
                    .is_err(),
                None => {
                    println!("skipped (client unavailable)");
                    continue;
                }
            },
            "plaid" => match plaid {
                Some(client) => client
                    .list_accounts(&enrollment.access_token)
                    .await
                    .is_err(),
                None => {
                    println!("skipped (client unavailable)");
                    continue;
                }
            },
            "simplefin" => match simplefin {
                Some(client) => client
                    .list_accounts(&enrollment.access_token)
                    .await
                    .is_err(),
                None => {
                    println!("skipped (client unavailable)");
                    continue;
                }
            },
            _ => {
                println!("skipped (unknown provider)");
                continue;
            }
        };

        if is_stale {
            println!("STALE (API returned error)");
            stale.push(enrollment);
        } else {
            println!("OK");
        }
    }

    if stale.is_empty() {
        println!("\nAll enrollments are valid.\n");
        return Ok(());
    }

    println!(
        "\nFound {} stale enrollment(s):",
        stale.len()
    );
    for e in &stale {
        println!(
            "  - {} ({}, enrollment: {})",
            e.institution_name, e.provider, truncate(&e.enrollment_id, 24)
        );
    }

    print!("\nMark these as deleted? (y/N): ");
    if read_line()?.trim().to_lowercase() != "y" {
        println!("Skipped.\n");
        return Ok(());
    }

    for e in &stale {
        sqlx::query(
            "UPDATE bank_enrollments SET deleted_at = NOW() WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(&e.id)
        .execute(pool)
        .await?;

        sqlx::query(
            "UPDATE bank_accounts SET deleted_at = NOW() WHERE enrollment_id = ? AND deleted_at IS NULL",
        )
        .bind(&e.id)
        .execute(pool)
        .await?;

        println!(
            "  Marked deleted: {} ({})",
            e.institution_name, e.provider
        );
    }

    println!("\nDone. {} enrollment(s) marked as deleted.\n", stale.len());

    Ok(())
}

// ----- Option 5: Sync SimpleFIN accounts -----

async fn sync_simplefin(
    pool: &sqlx::MySqlPool,
    simplefin: Option<&SimplefinClient>,
    config: &AppConfig,
) -> anyhow::Result<()> {
    let client = match simplefin {
        Some(c) => c,
        None => {
            println!("\nSimpleFIN is not configured.\n");
            return Ok(());
        }
    };

    let simplefin_cfg = config.simplefin.as_ref().unwrap();
    let access_url = &simplefin_cfg.access_url;

    println!("\nFetching accounts from SimpleFIN...");
    let account_set = client.list_accounts(access_url).await?;

    if account_set.accounts.is_empty() {
        println!("No accounts returned by SimpleFIN API.\n");
        return Ok(());
    }

    println!("SimpleFIN returned {} account(s):", account_set.accounts.len());
    for acct in &account_set.accounts {
        println!(
            "  {} | {} | balance: {} {} | org: {}",
            acct.name, acct.id, acct.balance, acct.currency, acct.org.display_name(),
        );
    }

    if !account_set.errors.is_empty() {
        for err in &account_set.errors {
            println!("  WARNING: {}", err);
        }
    }

    // Find or create the SimpleFIN enrollment
    let enrollment = sqlx::query_as::<_, EnrollmentWithUser>(
        "SELECT id, user_id FROM bank_enrollments WHERE provider = 'simplefin' AND deleted_at IS NULL LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;

    let enrollment_id = if let Some(ref e) = enrollment {
        println!("\nUsing existing SimpleFIN enrollment: {}", e.id);
        e.id.clone()
    } else {
        // Need a user to own the enrollment — pick one
        let users = list_users(pool).await?;
        if users.is_empty() {
            println!("\nNo users in the system. Cannot create enrollment.\n");
            return Ok(());
        }
        let user_id = if users.len() == 1 {
            users[0].id.clone()
        } else {
            println!("\nSelect user to own the SimpleFIN enrollment:");
            for (i, u) in users.iter().enumerate() {
                println!("  {}) {} ({})", i + 1, u.name, u.email);
            }
            print!("Select: ");
            let choice = read_line()?;
            let idx: usize = match choice.trim().parse::<usize>() {
                Ok(n) if n >= 1 && n <= users.len() => n - 1,
                _ => {
                    println!("Invalid selection.\n");
                    return Ok(());
                }
            };
            users[idx].id.clone()
        };

        let id = uuid::Uuid::new_v4().to_string();
        let ext_id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO bank_enrollments (id, user_id, enrollment_id, access_token, institution_name, provider) \
             VALUES (?, ?, ?, ?, 'SimpleFIN Bridge', 'simplefin')",
        )
        .bind(&id)
        .bind(&user_id)
        .bind(&ext_id)
        .bind(access_url)
        .execute(pool)
        .await?;

        println!("Created SimpleFIN enrollment: {}", id);
        id
    };

    // Get all existing local SimpleFIN accounts (across all users)
    let local_accounts = sqlx::query_as::<_, LocalSimplefinAccount>(
        "SELECT id, user_id, provider_account_id FROM bank_accounts \
         WHERE enrollment_id = ? AND deleted_at IS NULL",
    )
    .bind(&enrollment_id)
    .fetch_all(pool)
    .await?;

    let local_ids: HashSet<&str> = local_accounts.iter().map(|a| a.provider_account_id.as_str()).collect();
    let remote_ids: HashSet<&str> = account_set.accounts.iter().map(|a| a.id.as_str()).collect();

    // Find new accounts not yet in DB
    let new_accounts: Vec<_> = account_set.accounts.iter()
        .filter(|a| !local_ids.contains(a.id.as_str()))
        .collect();

    if !new_accounts.is_empty() {
        println!("\n{} new account(s) to assign:", new_accounts.len());
        for acct in &new_accounts {
            println!("  {} ({})", acct.name, acct.org.display_name());
        }

        // Get list of users for assignment
        let users = list_users(pool).await?;
        if users.is_empty() {
            println!("No users in the system. Cannot assign accounts.\n");
            return Ok(());
        }

        let assign_user_id = if users.len() == 1 {
            println!("Assigning to: {} ({})", users[0].name, users[0].email);
            users[0].id.clone()
        } else {
            println!("\nAssign new accounts to which user?");
            for (i, u) in users.iter().enumerate() {
                println!("  {}) {} ({})", i + 1, u.name, u.email);
            }
            print!("Select: ");
            let choice = read_line()?;
            let idx: usize = match choice.trim().parse::<usize>() {
                Ok(n) if n >= 1 && n <= users.len() => n - 1,
                _ => {
                    println!("Invalid selection.\n");
                    return Ok(());
                }
            };
            users[idx].id.clone()
        };

        for acct in &new_accounts {
            let account_id = uuid::Uuid::new_v4().to_string();
            let institution_name = acct.org.display_name();
            sqlx::query(
                "INSERT INTO bank_accounts \
                 (id, user_id, enrollment_id, provider_account_id, name, account_type, account_subtype, institution_name, status, provider) \
                 VALUES (?, ?, ?, ?, ?, ?, 'unknown', ?, 'open', 'simplefin')",
            )
            .bind(&account_id)
            .bind(&assign_user_id)
            .bind(&enrollment_id)
            .bind(&acct.id)
            .bind(&acct.name)
            .bind(&acct.currency)
            .bind(institution_name)
            .execute(pool)
            .await?;

            println!("  Added: {} ({})", acct.name, acct.id);
        }
    } else {
        println!("\nNo new accounts to add.");
    }

    // Soft-delete local accounts no longer returned by API
    let stale: Vec<_> = local_accounts.iter()
        .filter(|a| !remote_ids.contains(a.provider_account_id.as_str()))
        .collect();

    if !stale.is_empty() {
        println!("\n{} account(s) no longer on SimpleFIN — removing:", stale.len());
        for acct in &stale {
            sqlx::query(
                "UPDATE bank_accounts SET deleted_at = NOW() WHERE id = ? AND deleted_at IS NULL",
            )
            .bind(&acct.id)
            .execute(pool)
            .await?;
            println!("  Removed: {}", acct.provider_account_id);
        }
    }

    println!("\nSimpleFIN sync complete.\n");
    Ok(())
}

// ----- Option 6: Categorize uncategorized transactions -----

async fn categorize_uncategorized(pool: &sqlx::MySqlPool) -> anyhow::Result<()> {
    let rows = sqlx::query_as::<_, UncategorizedTxn>(
        "SELECT id, description, payee, CAST(amount AS CHAR) as amount, category \
         FROM transactions WHERE deleted_at IS NULL \
         AND (category IS NULL OR category = 'Expenses:Other/Miscellaneous' OR category = 'Income:Other')",
    )
    .fetch_all(pool)
    .await?;

    if rows.is_empty() {
        println!("\nNo uncategorized/Other transactions found.\n");
        return Ok(());
    }

    println!("\nFound {} uncategorized/Other transaction(s). Categorizing...", rows.len());

    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut updated = 0usize;
    let mut skipped = 0usize;

    for row in &rows {
        let amt: f64 = row.amount.parse().unwrap_or(0.0);
        let category = loperfin::categorize::categorize_transaction(
            &row.description,
            row.payee.as_deref(),
            amt,
        );

        // Skip if re-categorization would keep the same Other category
        if row.category.as_deref() == Some(&category) {
            skipped += 1;
            *counts.entry(category).or_insert(0) += 1;
            continue;
        }

        sqlx::query("UPDATE transactions SET category = ? WHERE id = ?")
            .bind(&category)
            .bind(&row.id)
            .execute(pool)
            .await?;

        updated += 1;
        *counts.entry(category).or_insert(0) += 1;
    }

    println!("Updated {} transaction(s) ({} unchanged):\n", updated, skipped);

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    for (cat, count) in &sorted {
        println!("  {:>5}  {}", count, cat);
    }
    println!();

    Ok(())
}

async fn list_users(pool: &sqlx::MySqlPool) -> anyhow::Result<Vec<UserRow>> {
    let users = sqlx::query_as::<_, UserRow>(
        "SELECT id, name, email FROM users ORDER BY name",
    )
    .fetch_all(pool)
    .await?;
    Ok(users)
}

#[derive(sqlx::FromRow)]
struct UserRow {
    id: String,
    name: String,
    email: String,
}

#[derive(sqlx::FromRow)]
struct EnrollmentWithUser {
    id: String,
    #[allow(dead_code)]
    user_id: String,
}

#[derive(sqlx::FromRow)]
struct LocalSimplefinAccount {
    id: String,
    #[allow(dead_code)]
    user_id: String,
    provider_account_id: String,
}

#[derive(sqlx::FromRow)]
struct UncategorizedTxn {
    id: String,
    description: String,
    payee: Option<String>,
    amount: String,
    category: Option<String>,
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() > max {
        format!("{}...", &s[..max - 3])
    } else {
        s.to_string()
    }
}

// Row types for direct DB queries

#[derive(sqlx::FromRow)]
struct EnrollmentRow {
    #[allow(dead_code)]
    id: String,
    #[allow(dead_code)]
    user_id: String,
    enrollment_id: String,
    institution_name: String,
    provider: String,
    item_id: Option<String>,
    created_at: chrono::NaiveDateTime,
    deleted_at: Option<chrono::NaiveDateTime>,
}

#[derive(sqlx::FromRow)]
struct EnrollmentWithToken {
    #[allow(dead_code)]
    id: String,
    enrollment_id: String,
    access_token: String,
    institution_name: String,
    #[allow(dead_code)]
    provider: String,
    #[allow(dead_code)]
    item_id: Option<String>,
    deleted_at: Option<chrono::NaiveDateTime>,
}

#[derive(sqlx::FromRow)]
struct AccountRow {
    #[allow(dead_code)]
    provider_account_id: String,
    name: String,
    account_type: String,
    account_subtype: String,
    institution_name: String,
    last_four: Option<String>,
    status: String,
    provider: String,
    #[allow(dead_code)]
    created_at: chrono::NaiveDateTime,
    deleted_at: Option<chrono::NaiveDateTime>,
}
