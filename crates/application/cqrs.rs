use async_trait::async_trait;

pub trait Command: Send {
    type Output;
}

#[async_trait]
pub trait CommandHandler<C: Command>: Send + Sync {
    type Error;
    async fn handle(&self, command: C) -> Result<C::Output, Self::Error>;
}

pub trait Query: Send {
    type Input;
}

#[async_trait]
pub trait QueryHandler<Q: Query>: Send + Sync {
    type Error;
    async fn handle(&self, query: Q) -> Result<Q::Input, Self::Error>;
}
