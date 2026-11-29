use adapters::{
    ArgonHasher, JsonWebTokenizer, PgRepository, RedisBlacklistCachedRepository, UserServicePorts,
};
use serde::Deserialize;
use test_utils::setup_test_containers;

pub async fn init_services() -> UserServicePorts<
    PgRepository,
    RedisBlacklistCachedRepository,
    JsonWebTokenizer,
    ArgonHasher<'static>,
> {
    let env = setup_test_containers().await.unwrap();

    let repo = PgRepository::new(&env.postgres_url, 25).await.unwrap();

    let blacklist_repo = RedisBlacklistCachedRepository::new(&env.redis_url)
        .await
        .unwrap();

    let tokenizer = JsonWebTokenizer::new("secret".as_bytes());

    let hasher = ArgonHasher::new();

    UserServicePorts {
        repo,
        blacklist_repo,
        hasher,
        tokenizer,
    }
}

#[derive(Debug, Deserialize)]
pub struct ResponseJson {
    pub code: u16,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct ResponseJsonValidate {
    pub username: String,
    pub role: String,
}
