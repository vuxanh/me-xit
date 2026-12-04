use testcontainers::{ContainerAsync, GenericImage, ImageExt, core::WaitFor, runners::AsyncRunner};

pub type Container = ContainerAsync<GenericImage>;

pub struct ContainerConfig {
    pub port: u16,
}

pub async fn setup_redis_container(
    config: ContainerConfig,
) -> Result<(Container, String), testcontainers::TestcontainersError> {
    let ContainerConfig { port } = config;

    let container = GenericImage::new("redis", "8.10-alpine")
        .with_wait_for(WaitFor::message_on_stdout(
            "Ready to accept connections tcp",
        ))
        .with_mapped_port(port, testcontainers::core::ContainerPort::Tcp(6379))
        .start()
        .await?;

    let host = container.get_host().await?;

    let url = format!("redis://{host}:{}", port);

    Ok((container, url))
}

pub async fn setup_postgres_container(
    config: ContainerConfig,
) -> Result<(Container, String), testcontainers::TestcontainersError> {
    let ContainerConfig { port } = config;
    let container = GenericImage::new("postgres", "18.7-alpine")
        .with_wait_for(WaitFor::message_on_stdout(
            "database system is ready to accept connections",
        ))
        .with_mapped_port(port, testcontainers::core::ContainerPort::Tcp(5432))
        .with_env_var("POSTGRES_USER", "postgres")
        .with_env_var("POSTGRES_PASSWORD", "postgres")
        .start()
        .await?;

    let host = container.get_host().await?;

    let url = format!("postgres://postgres:postgres@{host}:{port}/postgres?sslmode=disable");

    Ok((container, url))
}
