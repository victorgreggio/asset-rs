use crate::application::{DeleteAssetCommand, CommandHandler, Repository};
use crate::domain::Asset;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct DeleteAssetCommandHandler {
    repository: Arc<RwLock<Box<dyn Repository<Asset>>>>,
}

impl DeleteAssetCommandHandler {
    pub fn new(repository: Arc<RwLock<Box<dyn Repository<Asset>>>>) -> Self {
        Self { repository }
    }
}

#[async_trait::async_trait]
impl CommandHandler<DeleteAssetCommand> for DeleteAssetCommandHandler {
    type Error = crate::Error;

    async fn handle(&self, command: DeleteAssetCommand) -> Result<(), Self::Error> {
        let repo = self.repository.read().await;
        repo.delete(command.id).await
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
    async fn test_delete_asset_command_handler_success() {
        let mut mock_repo = MockAssetRepository::new();
        
        mock_repo
            .expect_delete()
            .with(eq(1))
            .times(1)
            .returning(|_| Ok(()));

        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = DeleteAssetCommandHandler::new(repository);
        let command = DeleteAssetCommand { id: 1 };

        let result = handler.handle(command).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_delete_asset_command_handler_not_found() {
        let mut mock_repo = MockAssetRepository::new();
        
        mock_repo
            .expect_delete()
            .with(eq(999))
            .times(1)
            .returning(|_| Err(crate::Error::NotFound));

        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = DeleteAssetCommandHandler::new(repository);
        let command = DeleteAssetCommand { id: 999 };

        let result = handler.handle(command).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), crate::Error::NotFound));
    }
}
