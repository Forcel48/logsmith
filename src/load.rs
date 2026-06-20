//! Record loading and normalization from newline-delimited JSON files.

use crate::error::{AppError, AppResult};
use crate::models::{LoadReport, LogRecord};
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Load records from a JSONL or NDJSON file and collect skip statistics.
pub fn load_records_from_path(path: &Path) -> AppResult<LoadReport> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut records = Vec::new();
    let mut total_rows = 0;
    let mut skipped_rows = 0;

    for (index, line) in reader.lines().enumerate() {
        total_rows += 1;
        let line = line?;
        match parse_record_line(records.len() as u64, index + 1, &line) {
            Ok(record) => records.push(record),
            Err(_) => skipped_rows += 1,
        }
    }

    Ok(LoadReport {
        records,
        total_rows,
        skipped_rows,
    })
}

fn parse_record_line(id: u64, source_line: usize, line: &str) -> AppResult<LogRecord> {
    let raw: Value = serde_json::from_str(line)?;
    let timestamp = raw
        .get("timestamp")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Message("missing timestamp".to_string()))?;
    let level = raw
        .get("level")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Message("missing level".to_string()))?;
    let service = raw
        .get("service")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Message("missing service".to_string()))?;
    let message = raw
        .get("message")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Message("missing message".to_string()))?;

    Ok(LogRecord {
        id,
        timestamp: DateTime::parse_from_rfc3339(timestamp)?.with_timezone(&Utc),
        level: level.to_string(),
        service: service.to_string(),
        message: message.to_string(),
        raw,
        source_line,
    })
}
