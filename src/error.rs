pub type AppResult<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Repository error: {0}")]
    Repository(String),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Not found")]
    NotFound,
    
    #[error("Internal error: {0}")]
    Internal(String),
    
    #[error("Database error: {0}")]
    DatabaseError(String),
    
    #[error("Domain error: {0}")]
    DomainError(String),
}

impl From<crate::domain::LocationValidationError> for Error {
    fn from(err: crate::domain::LocationValidationError) -> Self {
        Error::Validation(err.0)
    }
}
