use crate::application::{GetAssetQuery, QueryHandler, ReadRepository};
use crate::domain::Asset;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct GetAssetQueryHandler {
    repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>>,
}

impl GetAssetQueryHandler {
    pub fn new(repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>>) -> Self {
        Self { repository }
    }
}

#[async_trait::async_trait]
impl QueryHandler<GetAssetQuery> for GetAssetQueryHandler {
    type Error = crate::Error;

    async fn handle(&self, query: GetAssetQuery) -> Result<Option<crate::domain::Asset>, Self::Error> {
        let repo = self.repository.read().await;
        repo.get_by_id(query.id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::ReadRepository;
    use crate::domain::Asset;
    use mockall::predicate::*;
    use std::sync::Arc;
    use tokio::sync::RwLock;

    mockall::mock! {
        AssetReadRepository {}

        #[async_trait::async_trait]
        impl ReadRepository<Asset> for AssetReadRepository {
            async fn get_by_id(&self, id: u32) -> crate::AppResult<Option<Asset>>;
            async fn list(&self, skip: usize, take: usize) -> crate::AppResult<Vec<Asset>>;
            async fn count(&self) -> crate::AppResult<usize>;
        }
    }

    #[tokio::test]
    async fn test_get_asset_query_handler_found() {
        let mut mock_repo = MockAssetReadRepository::new();
        let asset = Asset::new(1, "Test Asset", "Test Description", 45.0, -120.0).unwrap();
        
        mock_repo
            .expect_get_by_id()
            .with(eq(1))
            .times(1)
            .returning(move |_| Ok(Some(asset.clone())));

        let repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = GetAssetQueryHandler::new(repository);
        let query = GetAssetQuery { id: 1 };

        let result = handler.handle(query).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_some());
    }

    #[tokio::test]
    async fn test_get_asset_query_handler_not_found() {
        let mut mock_repo = MockAssetReadRepository::new();
        
        mock_repo
            .expect_get_by_id()
            .with(eq(999))
            .times(1)
            .returning(|_| Ok(None));

        let repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = GetAssetQueryHandler::new(repository);
        let query = GetAssetQuery { id: 999 };

        let result = handler.handle(query).await;
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }
}
