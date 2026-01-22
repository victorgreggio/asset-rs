use crate::application::{UpdateAssetCommand, UpdateAssetCommandHandler, UseCase};
use crate::domain::Entity;
use crate::grpc::{UpdateAssetRequest, UpdateAssetResponse, AssetDto};

pub struct UpdateAssetUseCase {
    command_handler: UpdateAssetCommandHandler,
}

impl UpdateAssetUseCase {
    pub fn new(command_handler: UpdateAssetCommandHandler) -> Self {
        Self { command_handler }
    }
}

#[async_trait::async_trait]
impl UseCase for UpdateAssetUseCase {
    type Request = UpdateAssetRequest;
    type Response = UpdateAssetResponse;
    type Error = crate::Error;

    async fn handle(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let command = UpdateAssetCommand {
            id: request.id,
            name: request.name,
            description: request.description,
            latitude: request.latitude,
            longitude: request.longitude,
        };

        let asset: crate::domain::Asset = self.command_handler.handle_with_result(command).await?;

        let asset_dto = AssetDto {
            id: *asset.id(),
            name: asset.name().to_string(),
            description: asset.description().to_string(),
            latitude: asset.latitude(),
            longitude: asset.longitude(),
        };

        Ok(UpdateAssetResponse { asset: Some(asset_dto) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{UpdateAssetCommandHandler, Repository};
    use crate::domain::Asset;
    use crate::infrastructure::InMemoryAssetRepository;
    use std::sync::Arc;
    use tokio::sync::RwLock;

    #[tokio::test]
    async fn test_update_asset_use_case_success() {
        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(InMemoryAssetRepository::new())));
        
        // Create an asset first
        let asset = Asset::new(1, "Old Name", "Old Description", 45.0, -120.0).unwrap();
        repository.read().await.add(asset).await.unwrap();

        let command_handler = UpdateAssetCommandHandler::new(repository);
        let use_case = UpdateAssetUseCase::new(command_handler);

        let request = UpdateAssetRequest {
            id: 1,
            name: Some("New Name".to_string()),
            description: Some("New Description".to_string()),
            latitude: Some(46.0),
            longitude: Some(-121.0),
        };

        let result = use_case.handle(request).await;
        assert!(result.is_ok());
        let response = result.unwrap();
        assert!(response.asset.is_some());
        let asset_dto = response.asset.unwrap();
        assert_eq!(asset_dto.name, "New Name");
        assert_eq!(asset_dto.description, "New Description");
    }

    #[tokio::test]
    async fn test_update_asset_use_case_not_found() {
        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(InMemoryAssetRepository::new())));
        let command_handler = UpdateAssetCommandHandler::new(repository);
        let use_case = UpdateAssetUseCase::new(command_handler);

        let request = UpdateAssetRequest {
            id: 999,
            name: Some("New Name".to_string()),
            description: None,
            latitude: None,
            longitude: None,
        };

        let result = use_case.handle(request).await;
        assert!(result.is_err());
    }
}
