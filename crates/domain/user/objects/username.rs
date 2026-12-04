use core::fmt;

use regex::Regex;

use crate::user::{UserDomainError, UserDomainResult};

#[derive(Debug, Clone)]
pub struct Username {
    content: String,
}

impl Username {
    pub fn new(content: &str) -> UserDomainResult<Self> {
        if content.trim().is_empty() {
            return Err(UserDomainError::UsernameEmpty);
        }

        if content.len() < 3 {
            return Err(UserDomainError::UsernameTooShort);
        }

        if content.len() > 20 {
            return Err(UserDomainError::UsernameTooLong);
        }

        let regex =
            Regex::new(r"[a-zA-Z0-9_]").map_err(|e| UserDomainError::Parse(e.to_string()))?;

        if !regex.is_match(content) {
            return Err(UserDomainError::UsernameIllegal);
        }

        Ok(Self {
            content: content.to_string(),
        })
    }
}

impl fmt::Display for Username {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.content)
    }
}

#[cfg(test)]
mod test {
    use std::assert_matches;

    use crate::user::{UserDomainError, username::Username};

    #[test]
    fn new_works() {
        let name = Username::new("new_works").unwrap();

        assert_eq!(name.to_string(), "new_works");
    }

    #[test]
    fn new_fails_name_empty() {
        let name = Username::new("");

        assert!(name.is_err());

        assert_matches!(name.unwrap_err(), UserDomainError::UsernameEmpty);
    }

    #[test]
    fn new_fails_name_too_short() {
        let name = Username::new("12");

        assert!(name.is_err());

        assert_matches!(name.unwrap_err(), UserDomainError::UsernameTooShort);
    }

    #[test]
    fn new_fails_name_too_long() {
        let name = Username::new("Lorem ipsum dolor eu.");

        assert!(name.is_err());

        assert_matches!(name.unwrap_err(), UserDomainError::UsernameTooLong);
    }

    #[test]
    fn new_fails_name_has_illegal_character() {
        let name = Username::new("$#!@$%");

        assert!(name.is_err());

        assert_matches!(name.unwrap_err(), UserDomainError::UsernameIllegal);
    }
}
