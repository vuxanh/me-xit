use async_trait::async_trait;

use chrono::{DateTime, Utc};
use domain::UserID;
use mockall::automock;
use std::fmt::Debug;

use super::{CacheResult, tokenizer::TokenIdentity};

#[automock]
#[async_trait]
pub trait CachePort: Send + Sync + Debug {
    async fn add(&self, token_identity: TokenIdentity, now: DateTime<Utc>) -> CacheResult<()>;
    async fn exist(&self, id: UserID, now: DateTime<Utc>) -> CacheResult<bool>;
}
