// Only accessible within the application layer
pub(crate) trait Command: Send + Sync {}

#[async_trait::async_trait]
pub(crate) trait CommandHandler<T: Command>: Send + Sync {
    type Error: std::error::Error + Send + Sync;

    async fn handle(&self, command: T) -> Result<(), Self::Error>;
}

pub(crate) trait Query: Send + Sync {
    type Response: Send;
}

#[async_trait::async_trait]
pub(crate) trait QueryHandler<T: Query>: Send + Sync {
    type Error: std::error::Error + Send + Sync;
    async fn handle(&self, query: T) -> Result<T::Response, Self::Error>;
}
