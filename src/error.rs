//! Shared error types returned by CLI, loader, query, export, and UI layers.

use thiserror::Error;

/// Application error type shared across CLI, loader, query, and export code.
#[derive(Debug, Error)]
pub enum AppError {
    /// Wrapper for filesystem and terminal I/O failures.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// Wrapper for JSON parsing failures.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// Wrapper for RFC3339 timestamp parsing failures.
    #[error("timestamp parse error: {0}")]
    Chrono(#[from] chrono::ParseError),
    /// Wrapper for CSV writer failures.
    #[error("csv error: {0}")]
    Csv(#[from] csv::Error),
    /// Human-readable validation or domain error.
    #[error("{0}")]
    Message(String),
}

/// Standard result alias for the application.
pub type AppResult<T> = Result<T, AppError>;
