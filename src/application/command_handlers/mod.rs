mod create_asset;
mod delete_asset;
mod update_asset;

// Re-export command handlers
pub use create_asset::CreateAssetCommandHandler;
pub use delete_asset::DeleteAssetCommandHandler;
pub use update_asset::UpdateAssetCommandHandler;
