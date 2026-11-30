use std::sync::Arc;

use config::{AppConfig, Env};
use containers::{Container, ContainerConfig, setup_postgres_container, setup_redis_container};
use tokio::sync::OnceCell;

use crate::user::seed_data;

mod user;

pub async fn init_redis() -> Result<(Container, String), std::io::Error> {
    println!("Setting up redis...");

    let config = AppConfig::new(Env::Development).get_config("./config")?;

    let (redis, url) = setup_redis_container(ContainerConfig {
        port: config.blacklist_cache_port,
    })
    .await
    .map_err(|e| std::io::Error::other(e))?;

    println!("Done setup redis\n");

    Ok((redis, url))
}

pub async fn init_postgres() -> Result<(Container, String), std::io::Error> {
    println!("Setting up postgres...");

    let config = AppConfig::new(Env::Development).get_config("./config")?;

    let (postgres, url) = setup_postgres_container(ContainerConfig {
        port: config.database_port,
    })
    .await
    .unwrap();

    println!("Done setup postgres\n");

    println!("Seeding data...\n");

    seed_data(&url).await.unwrap();

    println!("Done seeding data\n");

    Ok((postgres, url))
}

pub struct TestEnv {
    _redis: Container,
    _postgres: Container,
    pub redis_url: String,
    pub postgres_url: String,
}

static TEST_ENV: OnceCell<Arc<TestEnv>> = OnceCell::const_new();

pub async fn setup_test_containers() -> Result<Arc<TestEnv>, std::io::Error> {
    let result = TEST_ENV
        .get_or_try_init(|| async {
            let (_redis, redis_url) = init_redis().await.map_err(|e| std::io::Error::other(e))?;

            let (_postgres, postgres_url) = init_postgres()
                .await
                .map_err(|e| std::io::Error::other(e))?;

            Ok::<_, std::io::Error>(Arc::new(TestEnv {
                _redis,
                _postgres,
                redis_url,
                postgres_url,
            }))
        })
        .await?;

    Ok(result.clone())
}

pub fn cleanup() {
    println!("starting cleanup...");
    if let Ok(out) = std::process::Command::new("podman")
        .args([
            "ps",
            "-aq",
            "--filter",
            "label=org.testcontainers.managed-by=testcontainers",
        ])
        .output()
    {
        let ids: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .map(String::from)
            .collect();

        if !ids.is_empty() {
            println!("removing containers\n{}", ids.join("\n"));
            let _ = std::process::Command::new("podman")
                .args(["rm", "-f"])
                .args(&ids)
                .status();
        }
    }

    println!("removing anonymous volumes...");

    let _ = std::process::Command::new("podman")
        .args(["volume", "prune", "--filter", "anonymous=true", "-f"])
        .status();
}
