use crate::application::{DeleteAssetCommand, DeleteAssetCommandHandler, CommandHandler, UseCase};
use crate::grpc::{DeleteAssetRequest, DeleteAssetResponse};

pub struct DeleteAssetUseCase {
    command_handler: DeleteAssetCommandHandler,
}

impl DeleteAssetUseCase {
    pub fn new(command_handler: DeleteAssetCommandHandler) -> Self {
        Self { command_handler }
    }
}

#[async_trait::async_trait]
impl UseCase for DeleteAssetUseCase {
    type Request = DeleteAssetRequest;
    type Response = DeleteAssetResponse;
    type Error = crate::Error;

    async fn handle(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let command = DeleteAssetCommand { id: request.id };
        self.command_handler.handle(command).await?;

        Ok(DeleteAssetResponse { success: true })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{DeleteAssetCommandHandler, Repository};
    use crate::domain::Asset;
    use crate::infrastructure::InMemoryAssetRepository;
    use std::sync::Arc;
    use tokio::sync::RwLock;

    #[tokio::test]
    async fn test_delete_asset_use_case_success() {
        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(InMemoryAssetRepository::new())));
        
        // Create an asset first
        let asset = Asset::new(1, "Test Asset", "Test Description", 45.0, -120.0).unwrap();
        repository.read().await.add(asset).await.unwrap();

        let command_handler = DeleteAssetCommandHandler::new(repository);
        let use_case = DeleteAssetUseCase::new(command_handler);

        let request = DeleteAssetRequest { id: 1 };
        let result = use_case.handle(request).await;
        
        assert!(result.is_ok());
        let response = result.unwrap();
        assert!(response.success);
    }

    #[tokio::test]
    async fn test_delete_asset_use_case_not_found() {
        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(InMemoryAssetRepository::new())));
        let command_handler = DeleteAssetCommandHandler::new(repository);
        let use_case = DeleteAssetUseCase::new(command_handler);

        let request = DeleteAssetRequest { id: 999 };
        let result = use_case.handle(request).await;
        
        assert!(result.is_err());
    }
}
