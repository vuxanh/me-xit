use regex::Regex;

use crate::user::{UserDomainError, UserDomainResult};

#[derive(Debug, Clone)]
pub struct DisplayName {
    inner: String,
}

impl DisplayName {
    pub fn new(name: Option<&str>) -> UserDomainResult<Self> {
        if let Some(inner) = name {
            if inner.trim().len() < 2 {
                return Err(UserDomainError::DisplayNameTooShort);
            }

            if inner.trim().len() > 64 {
                return Err(UserDomainError::DisplayNameTooLong);
            }

            let regex = Regex::new(r"[ \p{L}\p{M}\p{N}.'_-]")
                .map_err(|e| UserDomainError::Parse(e.to_string()))?;

            if !regex.is_match(inner) {
                return Err(UserDomainError::DisplayNameIllegal);
            }

            return Ok(Self {
                inner: inner.to_string(),
            });
        } else {
            // TODO: Generate random name
            Ok(Self {
                inner: "undefined".to_string(),
            })
        }
    }

    pub fn to_string(&self) -> String {
        self.inner.to_string()
    }
}
