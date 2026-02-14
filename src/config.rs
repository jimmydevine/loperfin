use config::{Config, Environment, File};
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub auth: AuthConfig,
    pub teller: Option<TellerConfig>,
    pub plaid: Option<PlaidConfig>,
    pub simplefin: Option<SimplefinConfig>,
    pub smtp: SmtpConfig,
    pub rentcast: Option<RentcastConfig>,
    pub rapidapi_vehicle: Option<RapidapiVehicleConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub static_dir: String,
}

#[derive(Debug, Deserialize, Clone)]
#[allow(dead_code)]
pub struct DatabaseConfig {
    pub backend: String,
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiration_hours: i64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from_address: String,
    pub from_name: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct TellerConfig {
    pub application_id: String,
    pub environment: String,
    pub certificate_path: String,
    pub private_key_path: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PlaidConfig {
    pub client_id: String,
    pub secret: String,
    pub environment: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SimplefinConfig {
    pub access_url: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RentcastConfig {
    pub api_key: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RapidapiVehicleConfig {
    pub api_key: String,
    pub api_host: String,
}

pub fn find_config_path() -> anyhow::Result<String> {
    if let Ok(path) = std::env::var("LOPERFIN_CONFIG") {
        return Ok(path);
    }

    if let Some(home) = std::env::var_os("HOME") {
        let installed = std::path::PathBuf::from(home)
            .join(".local/etc/loperfin/config.toml");
        if installed.exists() {
            return Ok(installed.to_string_lossy().to_string());
        }
    }

    if std::path::Path::new("config.toml").exists() {
        return Ok("config.toml".to_string());
    }

    anyhow::bail!(
        "No config found. Set LOPERFIN_CONFIG or place config.toml in the current directory."
    )
}

pub fn load_config() -> anyhow::Result<(AppConfig, String)> {
    let config_path = find_config_path()?;

    let config = Config::builder()
        .add_source(File::with_name(&config_path).required(true))
        .add_source(Environment::with_prefix("LOPERFIN").separator("__"))
        .build()?;

    let mut app_config: AppConfig = config.try_deserialize()?;

    // Resolve relative paths so tools work from any working directory.
    // Try: config file's parent dir, then the installed data dir.
    let config_dir = std::path::Path::new(&config_path)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();

    let data_dir = std::env::var_os("HOME").map(|h| {
        std::path::PathBuf::from(h).join(".local/share/loperfin")
    });

    let resolve = |rel: &str| -> String {
        let p = std::path::Path::new(rel);
        if p.is_absolute() {
            return rel.to_string();
        }
        let from_config = config_dir.join(p);
        if from_config.exists() {
            return from_config.to_string_lossy().to_string();
        }
        if let Some(ref dd) = data_dir {
            let from_data = dd.join(p);
            if from_data.exists() {
                return from_data.to_string_lossy().to_string();
            }
        }
        rel.to_string()
    };

    app_config.server.static_dir = resolve(&app_config.server.static_dir);

    if let Some(ref mut teller) = app_config.teller {
        teller.certificate_path = resolve(&teller.certificate_path);
        teller.private_key_path = resolve(&teller.private_key_path);
    }

    Ok((app_config, config_path))
}
