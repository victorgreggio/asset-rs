use crate::application::{ListAssetsQuery, QueryHandler, ReadRepository};
use crate::domain::Asset;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct ListAssetsQueryHandler {
    repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>>,
}

impl ListAssetsQueryHandler {
    pub fn new(repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>>) -> Self {
        Self { repository }
    }
}

#[async_trait::async_trait]
impl QueryHandler<ListAssetsQuery> for ListAssetsQueryHandler {
    type Error = crate::Error;

    async fn handle(&self, query: ListAssetsQuery) -> Result<Vec<crate::domain::Asset>, Self::Error> {
        let repo = self.repository.read().await;
        repo.list(query.skip, query.take).await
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
    async fn test_list_assets_query_handler_success() {
        let mut mock_repo = MockAssetReadRepository::new();
        let assets = vec![
            Asset::new(1, "Asset 1", "Description 1", 45.0, -120.0).unwrap(),
            Asset::new(2, "Asset 2", "Description 2", 46.0, -121.0).unwrap(),
        ];
        
        mock_repo
            .expect_list()
            .with(eq(0), eq(10))
            .times(1)
            .returning(move |_, _| Ok(assets.clone()));

        let repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = ListAssetsQueryHandler::new(repository);
        let query = ListAssetsQuery { skip: 0, take: 10 };

        let result = handler.handle(query).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn test_list_assets_query_handler_pagination() {
        let mut mock_repo = MockAssetReadRepository::new();
        
        mock_repo
            .expect_list()
            .with(eq(5), eq(3))
            .times(1)
            .returning(|_, _| Ok(vec![]));

        let repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(mock_repo)));

        let handler = ListAssetsQueryHandler::new(repository);
        let query = ListAssetsQuery { skip: 5, take: 3 };

        let result = handler.handle(query).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 0);
    }
}
