#[cfg(test)]
mod in_memory_repository;
mod sqlite_repository;

// In-memory repository is only for tests
#[cfg(test)]
pub use in_memory_repository::InMemoryAssetRepository;

// SQLite repository for production
pub use sqlite_repository::SqliteAssetRepository;
