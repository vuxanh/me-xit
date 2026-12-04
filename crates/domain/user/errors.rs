use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserDomainError {
    #[error("Avatar size should be between 128px and 512px with ratio 1")]
    AvatarWrongSize,

    #[error("Avatar image should be png, jpg or webp")]
    AvatarWrongMimeType,

    #[error("Display name should be more than 1 character")]
    DisplayNameTooShort,

    #[error("Display name should be less than 64 character")]
    DisplayNameTooLong,

    #[error("Display name should contain only alphanumeric characters")]
    DisplayNameIllegal,

    #[error("Username is empty")]
    UsernameEmpty,

    #[error("Username is less than 3 characters")]
    UsernameTooShort,

    #[error("Username is more than 20 characters")]
    UsernameTooLong,

    #[error("Username should contain only alphanumeric characters")]
    UsernameIllegal,

    #[error("Password hash should start with $")]
    PasswordHashWrongFormat,

    #[error("Parse error {0}")]
    Parse(String),
}

pub type UserDomainResult<T> = Result<T, UserDomainError>;
