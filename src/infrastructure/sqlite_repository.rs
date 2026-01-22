use crate::application::{ReadRepository, Repository};
use crate::domain::{Asset, Entity};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio_rusqlite::Connection;

pub struct SqliteAssetRepository {
    connection: Arc<RwLock<Connection>>,
}

impl SqliteAssetRepository {
    pub async fn new<P: AsRef<Path>>(db_path: P) -> crate::AppResult<Self> {
        let connection = Connection::open(db_path)
            .await
            .map_err(|e: rusqlite::Error| crate::Error::DatabaseError(format!("Failed to open database: {}", e)))?;
        
        let repo = Self {
            connection: Arc::new(RwLock::new(connection)),
        };
        
        // Initialize database schema
        repo.init_schema().await?;
        
        Ok(repo)
    }

    async fn init_schema(&self) -> crate::AppResult<()> {
        let conn = self.connection.write().await;
        conn.call(|conn| {
            conn.execute(
                "CREATE TABLE IF NOT EXISTS assets (
                    id INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    description TEXT NOT NULL,
                    latitude REAL NOT NULL,
                    longitude REAL NOT NULL
                )",
                [],
            )
        })
        .await
        .map_err(|e: tokio_rusqlite::Error<rusqlite::Error>| crate::Error::DatabaseError(format!("Failed to create table: {}", e)))?;
        
        Ok(())
    }
}

#[async_trait::async_trait]
impl ReadRepository<Asset> for SqliteAssetRepository {
    async fn get_by_id(&self, id: u32) -> crate::AppResult<Option<Asset>> {
        let conn = self.connection.read().await;
        let result = conn
            .call(move |conn| {
                let mut stmt = conn.prepare("SELECT id, name, description, latitude, longitude FROM assets WHERE id = ?1")?;
                let mut rows = stmt.query_map(rusqlite::params![id as i64], |row| {
                    Ok((
                        row.get::<_, i64>(0)? as u32,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, f64>(3)?,
                        row.get::<_, f64>(4)?,
                    ))
                })?;
                
                if let Some(row) = rows.next() {
                    let (id, name, description, latitude, longitude) = row?;
                    Ok(Some((id, name, description, latitude, longitude)))
                } else {
                    Ok(None)
                }
            })
            .await
            .map_err(|e: tokio_rusqlite::Error<rusqlite::Error>| crate::Error::DatabaseError(format!("Failed to query asset: {}", e)))?;

        match result {
            Some((id, name, description, latitude, longitude)) => {
                let asset = Asset::new(id, &name, &description, latitude, longitude)
                    .map_err(|e| crate::Error::DomainError(format!("Invalid asset data: {}", e)))?;
                Ok(Some(asset))
            }
            None => Ok(None),
        }
    }

    async fn list(&self, skip: usize, take: usize) -> crate::AppResult<Vec<Asset>> {
        let conn = self.connection.read().await;
        let results = conn
            .call(move |conn| {
                let mut stmt = conn.prepare(
                    "SELECT id, name, description, latitude, longitude FROM assets ORDER BY id LIMIT ?1 OFFSET ?2"
                )?;
                let rows = stmt.query_map(rusqlite::params![take as i64, skip as i64], |row| {
                    Ok((
                        row.get::<_, i64>(0)? as u32,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, f64>(3)?,
                        row.get::<_, f64>(4)?,
                    ))
                })?;
                
                let mut assets = Vec::new();
                for row in rows {
                    assets.push(row?);
                }
                Ok(assets)
            })
            .await
            .map_err(|e: tokio_rusqlite::Error<rusqlite::Error>| crate::Error::DatabaseError(format!("Failed to list assets: {}", e)))?;

        let mut result = Vec::new();
        for (id, name, description, latitude, longitude) in results {
            let asset = Asset::new(id, &name, &description, latitude, longitude)
                .map_err(|e| crate::Error::DomainError(format!("Invalid asset data: {}", e)))?;
            result.push(asset);
        }

        Ok(result)
    }

    async fn count(&self) -> crate::AppResult<usize> {
        let conn = self.connection.read().await;
        let count = conn
            .call(move |conn| {
                let mut stmt = conn.prepare("SELECT COUNT(*) FROM assets")?;
                let count: i64 = stmt.query_row([], |row| row.get(0))?;
                Ok(count as usize)
            })
            .await
            .map_err(|e: tokio_rusqlite::Error<rusqlite::Error>| crate::Error::DatabaseError(format!("Failed to count assets: {}", e)))?;

        Ok(count)
    }
}

#[async_trait::async_trait]
impl Repository<Asset> for SqliteAssetRepository {
    async fn add(&self, entity: Asset) -> crate::AppResult<Asset> {
        let id = *entity.id();
        let name = entity.name().to_string();
        let description = entity.description().to_string();
        let latitude = entity.latitude();
        let longitude = entity.longitude();

        let conn = self.connection.write().await;
        conn.call(move |conn| {
            conn.execute(
                "INSERT INTO assets (id, name, description, latitude, longitude) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![id as i64, name, description, latitude, longitude],
            )
        })
        .await
        .map_err(|e: tokio_rusqlite::Error<rusqlite::Error>| crate::Error::DatabaseError(format!("Failed to insert asset: {}", e)))?;

        Ok(entity)
    }

    async fn update(&self, entity: Asset) -> crate::AppResult<Asset> {
        let id = *entity.id();
        let name = entity.name().to_string();
        let description = entity.description().to_string();
        let latitude = entity.latitude();
        let longitude = entity.longitude();

        let conn = self.connection.write().await;
        let rows_affected = conn
            .call(move |conn| {
                conn.execute(
                    "UPDATE assets SET name = ?2, description = ?3, latitude = ?4, longitude = ?5 WHERE id = ?1",
                    rusqlite::params![id as i64, name, description, latitude, longitude],
                )
            })
            .await
            .map_err(|e: tokio_rusqlite::Error<rusqlite::Error>| crate::Error::DatabaseError(format!("Failed to update asset: {}", e)))?;

        if rows_affected == 0 {
            return Err(crate::Error::NotFound);
        }

        Ok(entity)
    }

    async fn delete(&self, id: u32) -> crate::AppResult<()> {
        let conn = self.connection.write().await;
        let rows_affected = conn
            .call(move |conn| {
                conn.execute("DELETE FROM assets WHERE id = ?1", rusqlite::params![id as i64])
            })
            .await
            .map_err(|e: tokio_rusqlite::Error<rusqlite::Error>| crate::Error::DatabaseError(format!("Failed to delete asset: {}", e)))?;

        if rows_affected == 0 {
            return Err(crate::Error::NotFound);
        }

        Ok(())
    }
}
