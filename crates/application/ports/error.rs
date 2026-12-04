use thiserror::Error;

#[derive(Error, Debug)]
pub enum RepositoryError {}

pub type RepoResult<T> = Result<T, RepositoryError>;

#[derive(Error, Debug)]
pub enum CacheError {}

pub type CacheResult<T> = Result<T, CacheError>;

#[derive(Error, Debug)]
pub enum HashError {}

pub type HashResult<T> = Result<T, HashError>;

#[derive(Error, Debug)]
pub enum TokenError {}

pub type TokenResult<T> = Result<T, TokenError>;
