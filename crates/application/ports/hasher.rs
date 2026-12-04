use chrono::{DateTime, Utc};
use domain::PasswordHash;
use mockall::automock;

use std::fmt::Debug;

use super::HashResult;

#[automock]
pub trait HasherPort: Send + Sync + Debug {
    fn hash(&self, password: &str, now: DateTime<Utc>) -> HashResult<PasswordHash>;
    fn verify(
        &self,
        password: &PasswordHash,
        password_hash: &PasswordHash,
        now: DateTime<Utc>,
    ) -> HashResult<bool>;
}
