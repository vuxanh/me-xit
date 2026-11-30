use std::{
    env::{self, VarError},
    io::Error,
    path::Path,
};

#[derive(Debug, PartialEq)]
pub enum Env {
    Production,
    Staging,
    Development,
}

impl Env {
    pub fn parse(app_env: &str) -> Result<Self, Error> {
        match app_env.to_lowercase().as_str() {
            "dev" | "development" => Ok(Self::Development),
            "stage" | "staging" => Ok(Self::Staging),
            "prod" | "production" => Ok(Self::Production),
            _ => Err(Error::other(format!("unsupported APP_ENV P{}", app_env))),
        }
    }

    fn from_env() -> Result<Self, Error> {
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());

        Self::parse(&app_env)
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

    fn read_env(&self, config_dir: impl AsRef<Path>) -> Result<(), Error> {
        Ok(match self.env {
            Env::Production => {
                dotenvy::from_path_override(config_dir.as_ref().join(".env.production"))
                    .map_err(|e| Error::other(e.to_string()))?
            }
            Env::Staging => dotenvy::from_path_override(config_dir.as_ref().join(".env.staging"))
                .map_err(|e| Error::other(e.to_string()))?,
            Env::Development => {
                dotenvy::from_path_override(config_dir.as_ref().join(".env.development"))
                    .map_err(|e| Error::other(e.to_string()))?
            }
        })
    }

    pub fn get_config(&self, config_dir: impl AsRef<Path>) -> Result<Config, Error> {
        self.read_env(config_dir)?;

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

#[cfg(test)]
mod test {
    use crate::{AppConfig, Config, Env, map_var_err};

    #[test]
    fn parse_env_works() {
        assert_eq!(Env::parse("development").unwrap(), Env::Development);
        assert_eq!(Env::parse("dev").unwrap(), Env::Development);
        assert_eq!(Env::parse("staging").unwrap(), Env::Staging);
        assert_eq!(Env::parse("stage").unwrap(), Env::Staging);
        assert_eq!(Env::parse("prod").unwrap(), Env::Production);
        assert_eq!(Env::parse("production").unwrap(), Env::Production);
    }

    #[test]
    fn parse_env_fails() {
        assert!(Env::parse("host").is_err());
    }

    #[test]
    fn from_env_works() {
        assert_eq!(Env::from_env().unwrap(), Env::Development);
    }

    #[test]
    fn app_config_new_works() {
        let config = AppConfig::new(Env::Development);
        assert_eq!(config.env, Env::Development);
    }

    #[test]
    fn app_config_default_works() {
        let config = AppConfig::default().unwrap();
        assert_eq!(config.env, Env::Development);
    }

    #[test]
    fn app_config_get_config_works() {
        let config = AppConfig::default().unwrap();
        let Config {
            domain,
            port,
            database_url,
            database_port,
            database_max_connection,
            blacklist_cache_url,
            blacklist_cache_port,
            jwt_secret,
        } = config.get_config("./config").unwrap();

        assert_eq!(domain, "127.0.0.1");
        assert_eq!(port, 4000);
        assert_eq!(database_url, "postgres-dev");
        assert_eq!(database_port, 5432);
        assert_eq!(database_max_connection, 25);
        assert_eq!(blacklist_cache_url, "redis");
        assert_eq!(blacklist_cache_port, 6379);
        assert_eq!(jwt_secret, "sercret");
    }

    #[test]
    fn app_config_read_env_works() {
        // Development environment
        let config_dev = AppConfig::new(Env::Development)
            .get_config("./config")
            .unwrap();

        assert_eq!(config_dev.database_url, "postgres-dev");

        // Staging environment
        let config_stage = AppConfig::new(Env::Staging).get_config("./config").unwrap();

        assert_eq!(config_stage.database_url, "postgres-stage");

        // Production environment
        let config_prod = AppConfig::new(Env::Production)
            .get_config("./config")
            .unwrap();

        assert_eq!(config_prod.database_url, "postgres-prod");
    }

    #[test]
    fn map_var_err_works() {
        let error = map_var_err(std::env::VarError::NotPresent, "DATABASE_URL");

        assert_eq!(error.kind(), std::io::ErrorKind::Other);
        assert_eq!(
            error.to_string(),
            "environment variable not found for key: DATABASE_URL"
        );
    }
}
