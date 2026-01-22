mod asset;

use crate::application::{
    CreateAssetCommandHandler, CreateAssetUseCase, DeleteAssetCommandHandler, DeleteAssetUseCase,
    GetAssetQueryHandler, GetAssetUseCase, ListAssetsQueryHandler, ListAssetsUseCase, ReadRepository,
    Repository, UpdateAssetCommandHandler, UpdateAssetUseCase,
};
use crate::domain::Asset;
use crate::infrastructure::SqliteAssetRepository;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct AssetService {
    create_asset_use_case: CreateAssetUseCase,
    get_asset_use_case: GetAssetUseCase,
    list_assets_use_case: ListAssetsUseCase,
    update_asset_use_case: UpdateAssetUseCase,
    delete_asset_use_case: DeleteAssetUseCase,
}

impl AssetService {
    pub async fn new(db_path: impl AsRef<std::path::Path> + Clone) -> crate::AppResult<Self> {
        // Create SQLite repository for write operations
        let sqlite_repo = SqliteAssetRepository::new(db_path.clone()).await?;
        let repository: Arc<RwLock<Box<dyn Repository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(sqlite_repo)));
        
        // Create SQLite repository for read operations (points to same database file)
        // Both instances will share the same database, ensuring data consistency
        let sqlite_repo_read = SqliteAssetRepository::new(db_path).await?;
        let read_repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>> =
            Arc::new(RwLock::new(Box::new(sqlite_repo_read)));

        // Create command handlers
        let create_handler = CreateAssetCommandHandler::new(repository.clone());
        let update_handler = UpdateAssetCommandHandler::new(repository.clone());
        let delete_handler = DeleteAssetCommandHandler::new(repository.clone());

        // Create query handlers
        let get_handler = GetAssetQueryHandler::new(read_repository.clone());
        let list_handler = ListAssetsQueryHandler::new(read_repository);

        // Create use cases
        let create_asset_use_case = CreateAssetUseCase::new(create_handler);
        let get_asset_use_case = GetAssetUseCase::new(get_handler);
        let list_assets_use_case = ListAssetsUseCase::new(list_handler);
        let update_asset_use_case = UpdateAssetUseCase::new(update_handler);
        let delete_asset_use_case = DeleteAssetUseCase::new(delete_handler);

        Ok(Self {
            create_asset_use_case,
            get_asset_use_case,
            list_assets_use_case,
            update_asset_use_case,
            delete_asset_use_case,
        })
    }
}

impl AssetService {
    pub fn create_asset_use_case(&self) -> &CreateAssetUseCase {
        &self.create_asset_use_case
    }

    pub fn get_asset_use_case(&self) -> &GetAssetUseCase {
        &self.get_asset_use_case
    }

    pub fn list_assets_use_case(&self) -> &ListAssetsUseCase {
        &self.list_assets_use_case
    }

    pub fn update_asset_use_case(&self) -> &UpdateAssetUseCase {
        &self.update_asset_use_case
    }

    pub fn delete_asset_use_case(&self) -> &DeleteAssetUseCase {
        &self.delete_asset_use_case
    }
}
