use core::fmt;

use crate::user::{UserDomainError, UserDomainResult};

#[derive(Debug)]
pub struct PasswordHash {
    hash: String,
}

impl PasswordHash {
    pub fn new(hash: &str) -> UserDomainResult<Self> {
        let hash = hash.to_string();

        if !hash.starts_with("$") || !hash.split("$").count() < 4 {
            return Err(UserDomainError::PasswordHashWrongFormat);
        }

        Ok(Self { hash })
    }

    pub fn from_trusted_hash(hash: &str) -> Self {
        Self {
            hash: hash.to_string(),
        }
    }

    pub fn to_string(&self) -> String {
        self.hash.to_string()
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.hash.as_bytes()
    }
}

impl fmt::Display for PasswordHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Password hash printing not allowed")
    }
}
