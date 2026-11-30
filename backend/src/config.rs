use anyhow::{Context, bail};

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub database_url_unpooled: Option<String>,
    pub jwt_secret: String,
    pub jwt_exp_hours: u64,
    pub port: u16,
    pub cors_origins: Vec<String>,
    pub static_dir: Option<String>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url =
            std::env::var("DATABASE_URL").context("DATABASE_URL environment variable is required")?;

        let database_url_unpooled = std::env::var("DATABASE_URL_UNPOOLED")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let jwt_secret =
            std::env::var("JWT_SECRET").context("JWT_SECRET environment variable is required")?;
        if jwt_secret.len() < 32 {
            bail!("JWT_SECRET must be at least 32 characters long");
        }

        let jwt_exp_hours = match std::env::var("JWT_EXP_HOURS") {
            Ok(val) => val
                .parse::<u64>()
                .context("JWT_EXP_HOURS must be a positive integer")?,
            Err(_) => 168,
        };

        let port = match std::env::var("PORT") {
            Ok(val) => val.parse::<u16>().context("PORT must be a valid u16")?,
            Err(_) => 8080,
        };

        let cors_origins = std::env::var("CORS_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:5173".to_string())
            .split(',')
            .map(|origin| origin.trim().to_string())
            .filter(|origin| !origin.is_empty())
            .collect();

        let static_dir = std::env::var("STATIC_DIR")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        Ok(Self {
            database_url,
            database_url_unpooled,
            jwt_secret,
            jwt_exp_hours,
            port,
            cors_origins,
            static_dir,
        })
    }
}
