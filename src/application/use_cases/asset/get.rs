use crate::application::{GetAssetQuery, GetAssetQueryHandler, QueryHandler, UseCase};
use crate::domain::Entity;
use crate::grpc::{GetAssetRequest, GetAssetResponse, AssetDto};

pub struct GetAssetUseCase {
    query_handler: GetAssetQueryHandler,
}

impl GetAssetUseCase {
    pub fn new(query_handler: GetAssetQueryHandler) -> Self {
        Self { query_handler }
    }
}

#[async_trait::async_trait]
impl UseCase for GetAssetUseCase {
    type Request = GetAssetRequest;
    type Response = GetAssetResponse;
    type Error = crate::Error;

    async fn handle(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let query = GetAssetQuery { id: request.id };
        let asset = self.query_handler.handle(query).await?;

        let asset_dto = asset.map(|a| AssetDto {
            id: *a.id(),
            name: a.name().to_string(),
            description: a.description().to_string(),
            latitude: a.latitude(),
            longitude: a.longitude(),
        });

        Ok(GetAssetResponse { asset: asset_dto })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{GetAssetQueryHandler, ReadRepository, Repository};
    use crate::domain::Asset;
    use crate::infrastructure::InMemoryAssetRepository;
    use std::sync::Arc;
    use tokio::sync::RwLock;

    #[tokio::test]
    async fn test_get_asset_use_case_success() {
        // Create repository and add an asset
        let repo_impl = InMemoryAssetRepository::new();
        let asset = Asset::new(1, "Test Asset", "Test Description", 45.0, -120.0).unwrap();
        repo_impl.add(asset).await.unwrap();
        
        // Use the same repository instance as ReadRepository
        let read_repo: Arc<RwLock<Box<dyn ReadRepository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(repo_impl)));
        let query_handler = GetAssetQueryHandler::new(read_repo);
        let use_case = GetAssetUseCase::new(query_handler);

        let request = GetAssetRequest { id: 1 };
        let result = use_case.handle(request).await;
        
        assert!(result.is_ok());
        let response = result.unwrap();
        assert!(response.asset.is_some());
        assert_eq!(response.asset.unwrap().id, 1);
    }

    #[tokio::test]
    async fn test_get_asset_use_case_not_found() {
        let repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(InMemoryAssetRepository::new())));
        let query_handler = GetAssetQueryHandler::new(repository);
        let use_case = GetAssetUseCase::new(query_handler);

        let request = GetAssetRequest { id: 999 };
        let result = use_case.handle(request).await;
        
        assert!(result.is_ok());
        let response = result.unwrap();
        assert!(response.asset.is_none());
    }
}
