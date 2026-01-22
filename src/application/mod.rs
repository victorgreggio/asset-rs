mod commands;
mod command_handlers;
mod cqrs;
mod queries;
mod query_handlers;
mod repository;
mod use_cases;

// Only expose use cases to the service layer
pub use use_cases::*;

// Re-export commands, queries, and handlers for use cases (pub(crate) for internal use)
pub(crate) use commands::*;
pub(crate) use cqrs::*;
pub(crate) use queries::*;
pub(crate) use repository::*;
// Note: command_handlers and query_handlers are explicitly re-exported below, not via wildcard

// Re-export handlers and queries for services layer (dependency injection only)
pub use command_handlers::{CreateAssetCommandHandler, DeleteAssetCommandHandler, UpdateAssetCommandHandler};
pub use query_handlers::{GetAssetQueryHandler, ListAssetsQueryHandler};
