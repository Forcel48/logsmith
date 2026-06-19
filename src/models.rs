use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LogRecord {
    pub id: u64,
    pub timestamp: DateTime<Utc>,
    pub level: String,
    pub service: String,
    pub message: String,
    pub raw: Value,
    pub source_line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadSummary {
    pub total_rows: usize,
    pub skipped_rows: usize,
}

#[derive(Debug, Clone)]
pub struct LoadReport {
    pub records: Vec<LogRecord>,
    pub total_rows: usize,
    pub skipped_rows: usize,
}
