use domain::UserDomainError;
use thiserror::Error;

use crate::ports::error::RepositoryError;

#[derive(Error, Debug)]
pub enum UserApplicationError {
    #[error("user not found")]
    NotFound,

    #[error("user already exists")]
    AlreadyExists,

    #[error("forbidden")]
    Forbidden,

    #[error(transparent)]
    Domain(#[from] UserDomainError),

    #[error("infrastructure error")]
    Infrastructure(#[source] RepositoryError),
}

pub type UserAppplicationResult<T> = std::result::Result<T, UserApplicationError>;
