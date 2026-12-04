use chrono::{DateTime, Utc};
use domain::UserID;
use mockall::automock;
use std::fmt::Debug;

use super::TokenResult;

#[derive(Debug)]
pub struct TokenID(String);

#[derive(Debug)]
pub struct TokenIdentity {
    pub user_id: UserID,
    pub token_id: TokenID,
    pub expires_at: DateTime<Utc>,
}

#[automock]
pub trait TokenPort: Send + Sync + Debug {
    fn generate_token(&self, idendity: TokenIdentity, now: DateTime<Utc>) -> TokenResult<String>;
    fn decode_token(&self, token: &str, now: DateTime<Utc>) -> TokenResult<TokenIdentity>;
}
