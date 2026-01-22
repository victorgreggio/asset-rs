use crate::application::{CreateAssetCommand, CommandHandler, Repository};
use crate::domain::Asset;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct CreateAssetCommandHandler {
    repository: Arc<RwLock<Box<dyn Repository<Asset>>>>,
    next_id: Arc<RwLock<u32>>,
}

impl CreateAssetCommandHandler {
    pub fn new(repository: Arc<RwLock<Box<dyn Repository<Asset>>>>) -> Self {
        Self {
            repository,
            next_id: Arc::new(RwLock::new(1)),
        }
    }

    pub async fn handle_with_result(&self, command: CreateAssetCommand) -> crate::AppResult<u32> {
        // Generate next ID
        let id = {
            let mut next_id = self.next_id.write().await;
            let current_id = *next_id;
            *next_id += 1;
            current_id
        };

        // Create asset entity
        let asset = Asset::new(
            id,
            &command.name,
            &command.description,
            command.latitude,
            command.longitude,
        )?;

        // Save to repository
        let repo = self.repository.read().await;
        repo.add(asset).await?;

        Ok(id)
    }
}

#[async_trait::async_trait]
impl CommandHandler<CreateAssetCommand> for CreateAssetCommandHandler {
    type Error = crate::Error;

    async fn handle(&self, command: CreateAssetCommand) -> Result<(), Self::Error> {
        self.handle_with_result(command).await.map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::Repository;
    use crate::domain::{Asset, Entity};
    use mockall::predicate::*;
    use std::sync::Arc;
    use tokio::sync::RwLock;

    mockall::mock! {
        AssetRepository {}

        #[async_trait::async_trait]
        impl Repository<Asset> for AssetRepository {
            async fn add(&self, entity: Asset) -> crate::AppResult<Asset>;
            async fn update(&self, entity: Asset) -> crate::AppResult<Asset>;
            async fn delete(&self, id: u32) -> crate::AppResult<()>;
        }

        #[async_trait::async_trait]
        impl crate::application::ReadRepository<Asset> for AssetRepository {
            async fn get_by_id(&self, id: u32) -> crate::AppResult<Option<Asset>>;
            async fn list(&self, skip: usize, take: usize) -> crate::AppResult<Vec<Asset>>;
            async fn count(&self) -> crate::AppResult<usize>;
        }
    }

    #[tokio::test]
    async fn test_create_asset_command_handler_success() {
        let mut mock_repo = MockAssetRepository::new();
        
        mock_repo
            .expect_add()
            .withf(move |a: &Asset| *a.id() == 1)
            .times(1)
            .returning(move |a| Ok(a.clone()));

        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = CreateAssetCommandHandler::new(repository);
        let command = CreateAssetCommand {
            name: "Test Asset".to_string(),
            description: "Test Description".to_string(),
            latitude: 45.0,
            longitude: -120.0,
        };

        let result = handler.handle_with_result(command).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 1);
    }

    #[tokio::test]
    async fn test_create_asset_command_handler_invalid_location() {
        let mock_repo = MockAssetRepository::new();
        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = CreateAssetCommandHandler::new(repository);
        let command = CreateAssetCommand {
            name: "Test Asset".to_string(),
            description: "Test Description".to_string(),
            latitude: 100.0, // Invalid latitude
            longitude: -120.0,
        };

        let result = handler.handle_with_result(command).await;
        assert!(result.is_err());
    }
}
