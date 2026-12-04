use std::pin::Pin;

use async_trait::async_trait;

use crate::ports::{
    CachePort, RepoResult, UserRepository, hasher::HasherPort, tokenizer::TokenPort,
};

#[async_trait]
pub trait UserUnitOfWork: Send + Sync {
    type Tx: UserTransaction;

    async fn begin(&self) -> RepoResult<Self::Tx>;
    async fn run<T, F>(&self, f: F) -> RepoResult<T>
    where
        T: Send,
        F: for<'t> FnOnce(&'t mut Self::Tx) -> BoxFuture<'t, RepoResult<T>> + Send,
    {
        let mut tx = self.begin().await?;

        match f(&mut tx).await {
            Ok(value) => {
                tx.commit().await?;
                Ok(value)
            }
            Err(e) => {
                let _ = tx.rollback().await;
                Err(e)
            }
        }
    }
}

#[async_trait]
pub trait UserTransaction: Send {
    fn repo(&mut self) -> &mut dyn UserRepository;

    async fn commit(self) -> RepoResult<()>;
    async fn rollback(self) -> RepoResult<()>;
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
