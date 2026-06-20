//! Shared data structures used across loading, querying, analytics, and export.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Normalized representation of one valid log entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LogRecord {
    /// Stable in-memory identifier assigned during loading.
    pub id: u64,
    /// Parsed timestamp normalized to UTC.
    pub timestamp: DateTime<Utc>,
    /// Log severity level.
    pub level: String,
    /// Service name associated with the record.
    pub service: String,
    /// Human-readable log message.
    pub message: String,
    /// Original JSON value preserved for detail rendering and JSONL export.
    pub raw: Value,
    /// One-based source line number in the input file.
    pub source_line: usize,
}

/// Compact loading statistics for one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadSummary {
    /// Number of rows encountered in the source file.
    pub total_rows: usize,
    /// Number of malformed or incomplete rows that were skipped.
    pub skipped_rows: usize,
}

/// Result of loading a log file including parsed records and skip counts.
#[derive(Debug, Clone)]
pub struct LoadReport {
    /// Successfully parsed log records.
    pub records: Vec<LogRecord>,
    /// Number of rows encountered in the source file.
    pub total_rows: usize,
    /// Number of malformed or incomplete rows that were skipped.
    pub skipped_rows: usize,
}
