use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("entity not found: {0}")]
    NotFound(&'static str),
    #[error("conflict: {0}")]
    Conflict(&'static str),
    #[error("validation failed: {0}")]
    Validation(&'static str),
    #[error("infrastructure error: {0}")]
    Infrastructure(String),
}

pub type AppResult<T> = Result<T, AppError>;
