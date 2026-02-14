use sqlx::mysql::MySqlPoolOptions;
use tracing_subscriber::EnvFilter;

use loperfin::config;
use loperfin::plaid;
use loperfin::routes;
use loperfin::simplefin;
use loperfin::state::AppState;
use loperfin::teller;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("loperfin=debug,tower_http=debug")),
        )
        .init();

    let (config, config_path) = config::load_config()?;
    tracing::info!("Configuration loaded from {}", config_path);

    let pool = MySqlPoolOptions::new()
        .max_connections(config.database.max_connections)
        .connect(&config.database.url)
        .await?;
    tracing::info!("Database connected");

    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("Migrations applied");

    // Reset any stale "syncing" status from prior crash
    loperfin::db::bank::reset_stale_sync_status(&pool).await?;

    let teller_client = match config.teller {
        Some(ref teller_cfg) => {
            let client = teller::TellerClient::new(teller_cfg)?;
            tracing::info!("Teller client initialized");
            Some(client)
        }
        None => {
            tracing::info!("Teller not configured, skipping");
            None
        }
    };

    let plaid_client = match config.plaid {
        Some(ref plaid_cfg) => {
            let client = plaid::PlaidClient::new(plaid_cfg);
            tracing::info!("Plaid client initialized ({})", plaid_cfg.environment);
            Some(client)
        }
        None => {
            tracing::info!("Plaid not configured, skipping");
            None
        }
    };

    let simplefin_client = config.simplefin.as_ref().map(|_| {
        tracing::info!("SimpleFIN client initialized");
        simplefin::SimplefinClient::new()
    });
    if config.simplefin.is_none() {
        tracing::info!("SimpleFIN not configured, skipping");
    }

    let static_dir = config.server.static_dir.clone();

    let state = AppState {
        db: pool,
        config: config.clone(),
        teller: teller_client,
        plaid: plaid_client,
        simplefin: simplefin_client,
    };

    let app = routes::create_router(state, &static_dir);

    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("loperfin listening on {}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
