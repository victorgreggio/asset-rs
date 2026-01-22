use crate::domain::Entity;

#[async_trait::async_trait]
pub trait ReadRepository<T: Entity>: Send + Sync 
where
    T::Id: 'static,
{
    async fn get_by_id(&self, id: T::Id) -> crate::AppResult<Option<T>>;
    async fn list(&self, skip: usize, take: usize) -> crate::AppResult<Vec<T>>;
    async fn count(&self) -> crate::AppResult<usize>;
    async fn exists(&self, id: T::Id) -> crate::AppResult<bool> {
        self.get_by_id(id).await.map(|e| e.is_some())
    }
    async fn is_empty(&self) -> crate::AppResult<bool> {
        self.count().await.map(|c| c == 0)
    }
}

#[async_trait::async_trait]
pub trait Repository<T: Entity>: ReadRepository<T> 
where
    T::Id: 'static,
{
    async fn add(&self, entity: T) -> crate::AppResult<T>;
    async fn update(&self, entity: T) -> crate::AppResult<T>;
    async fn delete(&self, id: T::Id) -> crate::AppResult<()>;
}