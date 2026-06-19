use thiserror::Error;

/// Application error type shared across CLI, loader, query, and export code.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("timestamp parse error: {0}")]
    Chrono(#[from] chrono::ParseError),
    #[error("csv error: {0}")]
    Csv(#[from] csv::Error),
    #[error("{0}")]
    Message(String),
}

/// Standard result alias for the application.
pub type AppResult<T> = Result<T, AppError>;
