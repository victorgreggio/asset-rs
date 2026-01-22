use crate::application::{ReadRepository, Repository};
use crate::domain::{Asset, Entity};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[cfg(test)]
pub struct InMemoryAssetRepository {
    data: Arc<RwLock<HashMap<u32, Asset>>>,
}

impl InMemoryAssetRepository {
    pub fn new() -> Self {
        Self {
            data: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryAssetRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl ReadRepository<Asset> for InMemoryAssetRepository {
    async fn get_by_id(&self, id: u32) -> crate::AppResult<Option<Asset>> {
        let data = self.data.read().await;
        Ok(data.get(&id).cloned())
    }

    async fn list(&self, skip: usize, take: usize) -> crate::AppResult<Vec<Asset>> {
        let data = self.data.read().await;
        let mut assets: Vec<Asset> = data.values().cloned().collect();
        assets.sort_by_key(|a| *a.id());
        Ok(assets.into_iter().skip(skip).take(take).collect())
    }

    async fn count(&self) -> crate::AppResult<usize> {
        let data = self.data.read().await;
        Ok(data.len())
    }
}

#[async_trait::async_trait]
impl Repository<Asset> for InMemoryAssetRepository {
    async fn add(&self, entity: Asset) -> crate::AppResult<Asset> {
        let mut data = self.data.write().await;
        let id = *entity.id();
        data.insert(id, entity.clone());
        Ok(entity)
    }

    async fn update(&self, entity: Asset) -> crate::AppResult<Asset> {
        let mut data = self.data.write().await;
        let id = *entity.id();
        if data.contains_key(&id) {
            data.insert(id, entity.clone());
            Ok(entity)
        } else {
            Err(crate::Error::NotFound)
        }
    }

    async fn delete(&self, id: u32) -> crate::AppResult<()> {
        let mut data = self.data.write().await;
        if data.remove(&id).is_some() {
            Ok(())
        } else {
            Err(crate::Error::NotFound)
        }
    }
}
