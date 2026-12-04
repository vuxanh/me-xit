use async_trait::async_trait;
use chrono::{DateTime, Utc};
use mockall::automock;

use domain::User;

use super::RepoResult;

#[automock]
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn register(&self, user: User, now: DateTime<Utc>) -> RepoResult<()>;
}
