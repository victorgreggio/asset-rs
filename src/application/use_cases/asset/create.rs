use crate::application::{CreateAssetCommand, CreateAssetCommandHandler, UseCase};
use crate::grpc::{CreateAssetRequest, CreateAssetResponse};

pub struct CreateAssetUseCase {
    command_handler: CreateAssetCommandHandler,
}

impl CreateAssetUseCase {
    pub fn new(command_handler: CreateAssetCommandHandler) -> Self {
        Self { command_handler }
    }
}

#[async_trait::async_trait]
impl UseCase for CreateAssetUseCase {
    type Request = CreateAssetRequest;
    type Response = CreateAssetResponse;
    type Error = crate::Error;

    async fn handle(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        // Create command from gRPC request
        let command = CreateAssetCommand {
            name: request.name,
            description: request.description,
            latitude: request.latitude,
            longitude: request.longitude,
        };

        // Execute command via handler
        let id = self.command_handler.handle_with_result(command).await?;

        // Return gRPC response directly
        Ok(CreateAssetResponse { id })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{CreateAssetCommandHandler, Repository};
    use crate::domain::Asset;
    use crate::infrastructure::InMemoryAssetRepository;
    use std::sync::Arc;
    use tokio::sync::RwLock;

    #[tokio::test]
    async fn test_create_asset_use_case_success() {
        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(InMemoryAssetRepository::new())));
        let command_handler = CreateAssetCommandHandler::new(repository);
        let use_case = CreateAssetUseCase::new(command_handler);

        let request = CreateAssetRequest {
            name: "Test Asset".to_string(),
            description: "Test Description".to_string(),
            latitude: 45.0,
            longitude: -120.0,
        };

        let result = use_case.handle(request).await;
        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.id, 1);
    }

    #[tokio::test]
    async fn test_create_asset_use_case_invalid_location() {
        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(InMemoryAssetRepository::new())));
        let command_handler = CreateAssetCommandHandler::new(repository);
        let use_case = CreateAssetUseCase::new(command_handler);

        let request = CreateAssetRequest {
            name: "Test Asset".to_string(),
            description: "Test Description".to_string(),
            latitude: 100.0, // Invalid latitude
            longitude: -120.0,
        };

        let result = use_case.handle(request).await;
        assert!(result.is_err());
    }
}
