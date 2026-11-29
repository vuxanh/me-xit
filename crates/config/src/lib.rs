use std::{
    env::{self, VarError},
    io::Error,
    path::Path,
};

#[derive(Debug)]
pub enum Env {
    Production,
    Staging,
    Development,
}

impl Env {
    pub fn from_env() -> Result<Self, Error> {
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());

        match app_env.to_lowercase().as_str() {
            "dev" | "development" => Ok(Self::Development),
            "stage" | "staging" => Ok(Self::Staging),
            "prod" | "production" => Ok(Self::Production),
            _ => Err(Error::other(format!("unsupported APP_ENV P{}", app_env))),
        }
    }
}

pub struct AppConfig {
    env: Env,
}

pub struct Config {
    pub domain: String,
    pub port: u16,
    pub database_url: String,
    pub database_port: u16,
    pub database_max_connection: u32,
    pub blacklist_cache_url: String,
    pub blacklist_cache_port: u16,
    pub jwt_secret: String,
}

impl AppConfig {
    pub fn new(env: Env) -> Self {
        AppConfig { env }
    }

    pub fn default() -> Result<Self, Error> {
        let env = Env::from_env().map_err(|e| Error::other(e.to_string()))?;

        Ok(AppConfig { env })
    }

    pub fn get_config(&self, config_dir: impl AsRef<Path>) -> Result<Config, Error> {
        match self.env {
            Env::Production => dotenvy::from_path(config_dir.as_ref().join(".env.production"))
                .map_err(|e| Error::other(e.to_string()))?,
            Env::Staging => dotenvy::from_path(config_dir.as_ref().join(".env.staging"))
                .map_err(|e| Error::other(e.to_string()))?,
            Env::Development => dotenvy::from_path(config_dir.as_ref().join(".env.development"))
                .map_err(|e| Error::other(e.to_string()))?,
        };

        let domain = env::var("DOMAIN").unwrap_or("127.0.0.1".to_string());

        let port: u16 = env::var("PORT")
            .unwrap_or("4000".to_string())
            .parse()
            .unwrap_or(4000);

        let database_url = env::var("DATABASE_URL").map_err(|e| map_var_err(e, "DATABASE_URL"))?;

        let database_port = env::var("DATABASE_PORT")
            .unwrap_or("5432".to_string())
            .parse()
            .unwrap_or(5432);

        let database_max_connection = env::var("DATABASE_MAX_CONNECTION")
            .unwrap_or("25".to_string())
            .parse()
            .unwrap_or(25);

        let blacklist_cache_url =
            env::var("REDIS_BLACKLIST_URL").map_err(|e| map_var_err(e, "REDIS_BLACKLIST_URL"))?;

        let blacklist_cache_port = env::var("REDIS_BLACKLIST_PORT")
            .unwrap_or("6379".to_string())
            .parse()
            .unwrap_or(6379);

        let jwt_secret = env::var("JWT_SECRET").map_err(|e| map_var_err(e, "JWT_SECRET"))?;

        Ok(Config {
            domain,
            port,
            database_url,
            database_port,
            database_max_connection,
            blacklist_cache_url,
            blacklist_cache_port,
            jwt_secret,
        })
    }
}

fn map_var_err(e: VarError, key: &str) -> Error {
    Error::other(format!("{} for key: {}", e.to_string(), key.to_string()))
}
