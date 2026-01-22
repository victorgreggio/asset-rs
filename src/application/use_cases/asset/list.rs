use crate::application::{ListAssetsQuery, ListAssetsQueryHandler, QueryHandler, UseCase};
use crate::domain::Entity;
use crate::grpc::{ListAssetsRequest, ListAssetsResponse, AssetDto};

pub struct ListAssetsUseCase {
    query_handler: ListAssetsQueryHandler,
}

impl ListAssetsUseCase {
    pub fn new(query_handler: ListAssetsQueryHandler) -> Self {
        Self { query_handler }
    }
}

#[async_trait::async_trait]
impl UseCase for ListAssetsUseCase {
    type Request = ListAssetsRequest;
    type Response = ListAssetsResponse;
    type Error = crate::Error;

    async fn handle(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let query = ListAssetsQuery {
            skip: request.skip as usize,
            take: request.take as usize,
        };
        let assets = self.query_handler.handle(query).await?;

        let assets_dto: Vec<AssetDto> = assets
            .into_iter()
            .map(|a| AssetDto {
                id: *a.id(),
                name: a.name().to_string(),
                description: a.description().to_string(),
                latitude: a.latitude(),
                longitude: a.longitude(),
            })
            .collect();

        let total = assets_dto.len() as u32;
        Ok(ListAssetsResponse {
            assets: assets_dto,
            total,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{ListAssetsQueryHandler, Repository, ReadRepository};
    use crate::domain::Asset;
    use crate::infrastructure::InMemoryAssetRepository;
    use std::sync::Arc;
    use tokio::sync::RwLock;

    #[tokio::test]
    async fn test_list_assets_use_case_success() {
        let repo_impl = InMemoryAssetRepository::new();
        
        // Add some assets
        let asset1 = Asset::new(1, "Asset 1", "Description 1", 45.0, -120.0).unwrap();
        let asset2 = Asset::new(2, "Asset 2", "Description 2", 46.0, -121.0).unwrap();
        repo_impl.add(asset1).await.unwrap();
        repo_impl.add(asset2).await.unwrap();

        let read_repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(repo_impl)));
        let query_handler = ListAssetsQueryHandler::new(read_repository);
        let use_case = ListAssetsUseCase::new(query_handler);

        let request = ListAssetsRequest { skip: 0, take: 10 };
        let result = use_case.handle(request).await;
        
        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.assets.len(), 2);
        assert_eq!(response.total, 2);
    }

    #[tokio::test]
    async fn test_list_assets_use_case_empty() {
        let repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(InMemoryAssetRepository::new())));
        let query_handler = ListAssetsQueryHandler::new(repository);
        let use_case = ListAssetsUseCase::new(query_handler);

        let request = ListAssetsRequest { skip: 0, take: 10 };
        let result = use_case.handle(request).await;
        
        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.assets.len(), 0);
        assert_eq!(response.total, 0);
    }
}
