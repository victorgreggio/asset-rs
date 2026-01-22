mod asset;

pub use asset::{
    CreateAssetUseCase, DeleteAssetUseCase, GetAssetUseCase, ListAssetsUseCase, UpdateAssetUseCase,
};

#[async_trait::async_trait]
pub trait UseCase: Send + Sync {
    type Request: Send;
    type Response: Send;
    type Error: std::error::Error + Send + Sync;
    async fn handle(&self, request: Self::Request) -> Result<Self::Response, Self::Error>;
}
