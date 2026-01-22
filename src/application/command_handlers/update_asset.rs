use crate::application::{UpdateAssetCommand, CommandHandler, Repository};
use crate::domain::Asset;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct UpdateAssetCommandHandler {
    repository: Arc<RwLock<Box<dyn Repository<Asset>>>>,
}

impl UpdateAssetCommandHandler {
    pub fn new(repository: Arc<RwLock<Box<dyn Repository<Asset>>>>) -> Self {
        Self { repository }
    }

    pub async fn handle_with_result(&self, command: UpdateAssetCommand) -> crate::AppResult<Asset> {
        let repo = self.repository.read().await;
        
        // Get existing asset
        let mut asset = repo.get_by_id(command.id).await?
            .ok_or_else(|| crate::Error::NotFound)?;

        // Update fields if provided
        if let Some(name) = command.name {
            asset.update_name(&name);
        }
        if let Some(description) = command.description {
            asset.update_description(&description);
        }
        if let Some(lat) = command.latitude {
            if let Some(long) = command.longitude {
                asset.update_location(lat, long)?;
            }
        }

        // Save updated asset
        drop(repo);
        let repo = self.repository.read().await;
        repo.update(asset.clone()).await?;

        Ok(asset)
    }
}

#[async_trait::async_trait]
impl CommandHandler<UpdateAssetCommand> for UpdateAssetCommandHandler {
    type Error = crate::Error;

    async fn handle(&self, command: UpdateAssetCommand) -> Result<(), Self::Error> {
        self.handle_with_result(command).await.map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::Repository;
    use crate::domain::Asset;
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
    async fn test_update_asset_command_handler_success() {
        let mut mock_repo = MockAssetRepository::new();
        let existing_asset = Asset::new(1, "Old Name", "Old Description", 45.0, -120.0).unwrap();
        let mut updated_asset = existing_asset.clone();
        updated_asset.update_name("New Name");
        
        mock_repo
            .expect_get_by_id()
            .with(eq(1))
            .times(1)
            .returning(move |_| Ok(Some(existing_asset.clone())));

        mock_repo
            .expect_update()
            .withf(move |a: &Asset| a.name() == "New Name")
            .times(1)
            .returning(move |a| Ok(a.clone()));

        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = UpdateAssetCommandHandler::new(repository);
        let command = UpdateAssetCommand {
            id: 1,
            name: Some("New Name".to_string()),
            description: None,
            latitude: None,
            longitude: None,
        };

        let result = handler.handle_with_result(command).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().name(), "New Name");
    }

    #[tokio::test]
    async fn test_update_asset_command_handler_not_found() {
        let mut mock_repo = MockAssetRepository::new();
        
        mock_repo
            .expect_get_by_id()
            .with(eq(999))
            .times(1)
            .returning(|_| Ok(None));

        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = UpdateAssetCommandHandler::new(repository);
        let command = UpdateAssetCommand {
            id: 999,
            name: Some("New Name".to_string()),
            description: None,
            latitude: None,
            longitude: None,
        };

        let result = handler.handle_with_result(command).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), crate::Error::NotFound));
    }
}
