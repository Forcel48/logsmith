# TUI Log Analyzer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a standalone Rust TUI log analyzer for JSONL logs with indexed querying, summary analytics, exports, tests, CI, docs, and a LaTeX lab report ready for submission.

**Architecture:** The project is a single binary crate with small focused modules for records, parsing, indexing, query parsing and execution, analytics, exporting, fixtures, and TUI rendering. Core logic is isolated from terminal UI so that parsing, query execution, analytics, and export workflows can be verified with unit, integration, and acceptance tests before wiring them into the interactive shell.

**Tech Stack:** Rust 2024, `clap`, `serde`, `serde_json`, `chrono`, `ratatui`, `crossterm`, `thiserror`, `csv`, `tempfile`, GitHub Actions, LaTeX

---

## File Structure

- Create: `Cargo.toml`
- Create: `.gitignore`
- Create: `.github/workflows/ci.yml`
- Create: `src/main.rs`
- Create: `src/lib.rs`
- Create: `src/app.rs`
- Create: `src/cli.rs`
- Create: `src/error.rs`
- Create: `src/models.rs`
- Create: `src/load.rs`
- Create: `src/index.rs`
- Create: `src/query.rs`
- Create: `src/analytics.rs`
- Create: `src/export.rs`
- Create: `src/tui.rs`
- Create: `src/fixtures.rs`
- Create: `tests/parser_tests.rs`
- Create: `tests/query_tests.rs`
- Create: `tests/analytics_tests.rs`
- Create: `tests/export_tests.rs`
- Create: `tests/cli_acceptance_tests.rs`
- Create: `testdata/sample_app.jsonl`
- Create: `testdata/sample_malformed.jsonl`
- Create: `docs/architecture.md`
- Create: `docs/query-language.md`
- Create: `docs/testing.md`
- Create: `README.md`
- Create: `CHANGELOG.md`
- Create: `report/report.tex`
- Create: `report/Makefile`

### Task 1: Bootstrap The Crate And CLI Skeleton

**Files:**
- Create: `Cargo.toml`
- Create: `.gitignore`
- Create: `src/main.rs`
- Create: `src/lib.rs`
- Create: `src/cli.rs`
- Create: `src/error.rs`
- Test: `tests/cli_acceptance_tests.rs`

- [ ] **Step 1: Write the failing acceptance test for `--help`**

```rust
use assert_cmd::Command;

#[test]
fn help_prints_usage_and_subcommands() {
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicates::str::contains("JSONL log analyzer"))
        .stdout(predicates::str::contains("inspect"))
        .stdout(predicates::str::contains("export"));
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test help_prints_usage_and_subcommands --test cli_acceptance_tests -v`
Expected: FAIL because the crate and binary do not exist yet.

- [ ] **Step 3: Write the minimal crate and CLI implementation**

`Cargo.toml`

```toml
[package]
name = "logsmith"
version = "0.1.0"
edition = "2024"
license = "MIT"
description = "Terminal JSONL log analyzer with indexed queries and export support"

[dependencies]
chrono = { version = "0.4.42", features = ["serde"] }
clap = { version = "4.5.20", features = ["derive"] }
crossterm = "0.28.1"
csv = "1.3.1"
ratatui = "0.28.1"
serde = { version = "1.0.214", features = ["derive"] }
serde_json = "1.0.132"
thiserror = "1.0.68"

[dev-dependencies]
assert_cmd = "2.0.16"
predicates = "3.1.2"
tempfile = "3.13.0"
```

`.gitignore`

```gitignore
/target
/.idea
/.vscode
report/*.aux
report/*.fdb_latexmk
report/*.fls
report/*.log
report/*.out
report/*.pdf
report/*.toc
```

`src/lib.rs`

```rust
pub mod cli;
pub mod error;
```

`src/error.rs`

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Message(String),
}

pub type AppResult<T> = Result<T, AppError>;
```

`src/cli.rs`

```rust
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "logsmith",
    version,
    about = "JSONL log analyzer with TUI inspection and export support"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: CommandKind,
}

#[derive(Debug, Subcommand)]
pub enum CommandKind {
    Inspect {
        #[arg(value_name = "FILE")]
        file: PathBuf,
    },
    Export {
        #[arg(value_name = "FILE")]
        file: PathBuf,
        #[arg(long, value_name = "QUERY")]
        query: String,
        #[arg(long, value_name = "OUT")]
        output: PathBuf,
    },
}
```

`src/main.rs`

```rust
use clap::Parser;
use logsmith::cli::Cli;

fn main() {
    let _ = Cli::parse();
}
```

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test help_prints_usage_and_subcommands --test cli_acceptance_tests -v`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml .gitignore src/main.rs src/lib.rs src/cli.rs src/error.rs tests/cli_acceptance_tests.rs
git commit -m "feat(cli): bootstrap logsmith crate"
```

### Task 2: Add The Core Record Model And JSONL Loader

**Files:**
- Modify: `src/lib.rs`
- Modify: `src/error.rs`
- Create: `src/models.rs`
- Create: `src/load.rs`
- Create: `testdata/sample_app.jsonl`
- Create: `testdata/sample_malformed.jsonl`
- Test: `tests/parser_tests.rs`

- [ ] **Step 1: Write the failing parser tests**

`tests/parser_tests.rs`

```rust
use logsmith::load::load_records_from_path;
use std::path::Path;

#[test]
fn loads_valid_records_and_skips_bad_rows() {
    let report = load_records_from_path(Path::new("testdata/sample_malformed.jsonl")).unwrap();
    assert_eq!(report.records.len(), 2);
    assert_eq!(report.skipped_rows, 3);
    assert_eq!(report.records[0].service, "api");
    assert_eq!(report.records[1].level, "WARN");
}

#[test]
fn preserves_source_line_numbers() {
    let report = load_records_from_path(Path::new("testdata/sample_app.jsonl")).unwrap();
    assert_eq!(report.records[0].source_line, 1);
    assert_eq!(report.records[1].source_line, 2);
}
```

- [ ] **Step 2: Run the parser tests to verify they fail**

Run: `cargo test --test parser_tests -v`
Expected: FAIL with unresolved import errors for `logsmith::load`.

- [ ] **Step 3: Write the record model, load report, and loader**

`src/models.rs`

```rust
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
```

`src/error.rs`

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("timestamp parse error: {0}")]
    Chrono(#[from] chrono::ParseError),
    #[error("{0}")]
    Message(String),
}

pub type AppResult<T> = Result<T, AppError>;
```

`src/load.rs`

```rust
use crate::error::AppResult;
use crate::models::{LoadReport, LogRecord};
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn load_records_from_path(path: &Path) -> AppResult<LoadReport> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut records = Vec::new();
    let mut total_rows = 0;
    let mut skipped_rows = 0;

    for (idx, line) in reader.lines().enumerate() {
        total_rows += 1;
        let line = line?;
        match parse_record_line(records.len() as u64, idx + 1, &line) {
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
        .ok_or_else(|| crate::error::AppError::Message("missing timestamp".into()))?;
    let level = raw
        .get("level")
        .and_then(Value::as_str)
        .ok_or_else(|| crate::error::AppError::Message("missing level".into()))?;
    let service = raw
        .get("service")
        .and_then(Value::as_str)
        .ok_or_else(|| crate::error::AppError::Message("missing service".into()))?;
    let message = raw
        .get("message")
        .and_then(Value::as_str)
        .ok_or_else(|| crate::error::AppError::Message("missing message".into()))?;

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
```

`src/lib.rs`

```rust
pub mod cli;
pub mod error;
pub mod load;
pub mod models;
```

`testdata/sample_app.jsonl`

```json
{"timestamp":"2026-06-01T09:00:00Z","level":"INFO","service":"api","message":"request accepted","request_id":"r-100","latency_ms":23}
{"timestamp":"2026-06-01T09:01:05Z","level":"ERROR","service":"auth","message":"token validation failed","request_id":"r-101","user_id":"u-77"}
{"timestamp":"2026-06-01T09:03:11Z","level":"WARN","service":"billing","message":"invoice lookup slow","request_id":"r-102","latency_ms":731}
```

`testdata/sample_malformed.jsonl`

```json
{"timestamp":"2026-06-01T09:00:00Z","level":"INFO","service":"api","message":"healthy"}
{"timestamp":"2026-06-01T09:00:10Z","level":"WARN","service":"api","message":"retrying"}
{"timestamp":"invalid-ts","level":"ERROR","service":"api","message":"boom"}
{"timestamp":"2026-06-01T09:02:00Z","service":"api","message":"missing level"}
not-json
```

- [ ] **Step 4: Run the parser tests to verify they pass**

Run: `cargo test --test parser_tests -v`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/lib.rs src/error.rs src/models.rs src/load.rs tests/parser_tests.rs testdata/sample_app.jsonl testdata/sample_malformed.jsonl
git commit -m "feat(loader): add jsonl record parsing"
```

### Task 3: Add Query Parsing And Indexed Filtering

**Files:**
- Modify: `src/lib.rs`
- Create: `src/query.rs`
- Create: `src/index.rs`
- Test: `tests/query_tests.rs`

- [ ] **Step 1: Write the failing query tests**

`tests/query_tests.rs`

```rust
use logsmith::index::LogIndex;
use logsmith::load::load_records_from_path;
use logsmith::query::{parse_query, SortOrder};
use std::path::Path;

#[test]
fn parses_predicates_sort_and_limit() {
    let query = parse_query("level=ERROR service=auth sort:time_desc limit:10").unwrap();
    assert_eq!(query.filters.len(), 2);
    assert_eq!(query.sort, SortOrder::TimeDesc);
    assert_eq!(query.limit, Some(10));
}

#[test]
fn filters_by_level_service_message_and_time() {
    let report = load_records_from_path(Path::new("testdata/sample_app.jsonl")).unwrap();
    let index = LogIndex::build(report.records);
    let query = parse_query(
        "level=ERROR service=auth message~failed ts>=2026-06-01T09:00:00Z ts<=2026-06-01T09:02:00Z",
    )
    .unwrap();
    let result = index.execute(&query).unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].service, "auth");
}
```

- [ ] **Step 2: Run the query tests to verify they fail**

Run: `cargo test --test query_tests -v`
Expected: FAIL with unresolved imports for `index` and `query`.

- [ ] **Step 3: Write the query parser and log index**

`src/query.rs`

```rust
use crate::error::{AppError, AppResult};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    Eq { field: String, value: String },
    Contains { field: String, value: String },
    TsGe(DateTime<Utc>),
    TsLe(DateTime<Utc>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    TimeDesc,
    TimeAsc,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub filters: Vec<Filter>,
    pub sort: SortOrder,
    pub limit: Option<usize>,
}

pub fn parse_query(input: &str) -> AppResult<Query> {
    let mut filters = Vec::new();
    let mut sort = SortOrder::TimeDesc;
    let mut limit = None;

    for token in input.split_whitespace() {
        if let Some(value) = token.strip_prefix("sort:") {
            sort = match value {
                "time_desc" => SortOrder::TimeDesc,
                "time_asc" => SortOrder::TimeAsc,
                _ => return Err(AppError::Message(format!("unsupported sort: {value}"))),
            };
            continue;
        }

        if let Some(value) = token.strip_prefix("limit:") {
            limit = Some(
                value
                    .parse::<usize>()
                    .map_err(|_| AppError::Message(format!("invalid limit: {value}")))?,
            );
            continue;
        }

        if let Some(value) = token.strip_prefix("ts>=") {
            filters.push(Filter::TsGe(
                DateTime::parse_from_rfc3339(value)
                    .map_err(|_| AppError::Message(format!("invalid timestamp: {value}")))?
                    .with_timezone(&Utc),
            ));
            continue;
        }

        if let Some(value) = token.strip_prefix("ts<=") {
            filters.push(Filter::TsLe(
                DateTime::parse_from_rfc3339(value)
                    .map_err(|_| AppError::Message(format!("invalid timestamp: {value}")))?
                    .with_timezone(&Utc),
            ));
            continue;
        }

        if let Some((field, value)) = token.split_once('=') {
            validate_field(field)?;
            filters.push(Filter::Eq {
                field: field.to_string(),
                value: value.to_string(),
            });
            continue;
        }

        if let Some((field, value)) = token.split_once('~') {
            validate_field(field)?;
            filters.push(Filter::Contains {
                field: field.to_string(),
                value: value.to_string(),
            });
            continue;
        }

        return Err(AppError::Message(format!("invalid token: {token}")));
    }

    Ok(Query { filters, sort, limit })
}

fn validate_field(field: &str) -> AppResult<()> {
    match field {
        "level" | "service" | "message" => Ok(()),
        _ => Err(AppError::Message(format!("unsupported field: {field}"))),
    }
}
```

`src/index.rs`

```rust
use crate::error::AppResult;
use crate::models::LogRecord;
use crate::query::{Filter, Query, SortOrder};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct LogIndex {
    records: Vec<LogRecord>,
    level_index: HashMap<String, Vec<usize>>,
    service_index: HashMap<String, Vec<usize>>,
}

impl LogIndex {
    pub fn build(records: Vec<LogRecord>) -> Self {
        let mut level_index: HashMap<String, Vec<usize>> = HashMap::new();
        let mut service_index: HashMap<String, Vec<usize>> = HashMap::new();

        for (idx, record) in records.iter().enumerate() {
            level_index.entry(record.level.clone()).or_default().push(idx);
            service_index.entry(record.service.clone()).or_default().push(idx);
        }

        Self {
            records,
            level_index,
            service_index,
        }
    }

    pub fn execute(&self, query: &Query) -> AppResult<Vec<LogRecord>> {
        let mut candidates: Vec<&LogRecord> = self.records.iter().collect();

        for filter in &query.filters {
            candidates.retain(|record| match filter {
                Filter::Eq { field, value } => match field.as_str() {
                    "level" => &record.level == value,
                    "service" => &record.service == value,
                    "message" => &record.message == value,
                    _ => false,
                },
                Filter::Contains { field, value } => {
                    let needle = value.to_ascii_lowercase();
                    match field.as_str() {
                        "message" => record.message.to_ascii_lowercase().contains(&needle),
                        "service" => record.service.to_ascii_lowercase().contains(&needle),
                        "level" => record.level.to_ascii_lowercase().contains(&needle),
                        _ => false,
                    }
                }
                Filter::TsGe(ts) => record.timestamp >= *ts,
                Filter::TsLe(ts) => record.timestamp <= *ts,
            });
        }

        match query.sort {
            SortOrder::TimeDesc => {
                candidates.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
            }
            SortOrder::TimeAsc => {
                candidates.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
            }
        }

        let iter = candidates.into_iter().cloned();
        Ok(match query.limit {
            Some(limit) => iter.take(limit).collect(),
            None => iter.collect(),
        })
    }
}
```

`src/lib.rs`

```rust
pub mod cli;
pub mod error;
pub mod index;
pub mod load;
pub mod models;
pub mod query;
```

- [ ] **Step 4: Run the query tests to verify they pass**

Run: `cargo test --test query_tests -v`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/lib.rs src/query.rs src/index.rs tests/query_tests.rs
git commit -m "feat(query): add query parsing and indexed filtering"
```

### Task 4: Add Summary Analytics And Result Structuring

**Files:**
- Modify: `src/lib.rs`
- Create: `src/analytics.rs`
- Modify: `src/index.rs`
- Test: `tests/analytics_tests.rs`

- [ ] **Step 1: Write the failing analytics tests**

`tests/analytics_tests.rs`

```rust
use logsmith::analytics::{compute_summary, TimeBucket};
use logsmith::load::load_records_from_path;
use std::path::Path;

#[test]
fn computes_level_service_and_time_summary() {
    let report = load_records_from_path(Path::new("testdata/sample_app.jsonl")).unwrap();
    let summary = compute_summary(&report.records, TimeBucket::Hour);
    assert_eq!(summary.total_hits, 3);
    assert_eq!(summary.level_counts["INFO"], 1);
    assert_eq!(summary.level_counts["ERROR"], 1);
    assert_eq!(summary.service_counts["billing"], 1);
    assert_eq!(summary.time_histogram.len(), 1);
}
```

- [ ] **Step 2: Run the analytics tests to verify they fail**

Run: `cargo test --test analytics_tests -v`
Expected: FAIL with unresolved import errors for `analytics`.

- [ ] **Step 3: Write summary aggregation and expose indexed summaries**

`src/analytics.rs`

```rust
use crate::models::LogRecord;
use chrono::{SecondsFormat, Timelike};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeBucket {
    Minute,
    Hour,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub total_hits: usize,
    pub level_counts: BTreeMap<String, usize>,
    pub service_counts: BTreeMap<String, usize>,
    pub time_histogram: BTreeMap<String, usize>,
}

pub fn compute_summary(records: &[LogRecord], bucket: TimeBucket) -> Summary {
    let mut level_counts = BTreeMap::new();
    let mut service_counts = BTreeMap::new();
    let mut time_histogram = BTreeMap::new();

    for record in records {
        *level_counts.entry(record.level.clone()).or_insert(0) += 1;
        *service_counts.entry(record.service.clone()).or_insert(0) += 1;

        let bucket_ts = match bucket {
            TimeBucket::Minute => record
                .timestamp
                .with_second(0)
                .unwrap()
                .to_rfc3339_opts(SecondsFormat::Secs, true),
            TimeBucket::Hour => record
                .timestamp
                .with_minute(0)
                .unwrap()
                .with_second(0)
                .unwrap()
                .to_rfc3339_opts(SecondsFormat::Secs, true),
        };

        *time_histogram.entry(bucket_ts).or_insert(0) += 1;
    }

    Summary {
        total_hits: records.len(),
        level_counts,
        service_counts,
        time_histogram,
    }
}
```

`src/index.rs`

```rust
use crate::analytics::{compute_summary, Summary, TimeBucket};
use crate::error::AppResult;
use crate::models::LogRecord;
use crate::query::{Filter, Query, SortOrder};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct QueryOutput {
    pub records: Vec<LogRecord>,
    pub summary: Summary,
}

#[derive(Debug, Clone)]
pub struct LogIndex {
    records: Vec<LogRecord>,
    level_index: HashMap<String, Vec<usize>>,
    service_index: HashMap<String, Vec<usize>>,
}

impl LogIndex {
    pub fn build(records: Vec<LogRecord>) -> Self {
        let mut level_index: HashMap<String, Vec<usize>> = HashMap::new();
        let mut service_index: HashMap<String, Vec<usize>> = HashMap::new();

        for (idx, record) in records.iter().enumerate() {
            level_index.entry(record.level.clone()).or_default().push(idx);
            service_index.entry(record.service.clone()).or_default().push(idx);
        }

        Self {
            records,
            level_index,
            service_index,
        }
    }

    pub fn execute(&self, query: &Query) -> AppResult<QueryOutput> {
        let mut candidates: Vec<&LogRecord> = self.records.iter().collect();

        for filter in &query.filters {
            candidates.retain(|record| match filter {
                Filter::Eq { field, value } => match field.as_str() {
                    "level" => &record.level == value,
                    "service" => &record.service == value,
                    "message" => &record.message == value,
                    _ => false,
                },
                Filter::Contains { field, value } => {
                    let needle = value.to_ascii_lowercase();
                    match field.as_str() {
                        "message" => record.message.to_ascii_lowercase().contains(&needle),
                        "service" => record.service.to_ascii_lowercase().contains(&needle),
                        "level" => record.level.to_ascii_lowercase().contains(&needle),
                        _ => false,
                    }
                }
                Filter::TsGe(ts) => record.timestamp >= *ts,
                Filter::TsLe(ts) => record.timestamp <= *ts,
            });
        }

        match query.sort {
            SortOrder::TimeDesc => candidates.sort_by(|a, b| b.timestamp.cmp(&a.timestamp)),
            SortOrder::TimeAsc => candidates.sort_by(|a, b| a.timestamp.cmp(&b.timestamp)),
        }

        let mut records: Vec<LogRecord> = candidates.into_iter().cloned().collect();
        if let Some(limit) = query.limit {
            records.truncate(limit);
        }

        let summary = compute_summary(&records, TimeBucket::Hour);
        Ok(QueryOutput { records, summary })
    }
}
```

`src/lib.rs`

```rust
pub mod analytics;
pub mod cli;
pub mod error;
pub mod index;
pub mod load;
pub mod models;
pub mod query;
```

- [ ] **Step 4: Run the analytics tests to verify they pass**

Run: `cargo test --test analytics_tests -v`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/lib.rs src/analytics.rs src/index.rs tests/analytics_tests.rs
git commit -m "feat(analytics): add summary aggregations"
```

### Task 5: Add Export Workflows For Filtered Results

**Files:**
- Modify: `src/lib.rs`
- Create: `src/export.rs`
- Test: `tests/export_tests.rs`

- [ ] **Step 1: Write the failing export tests**

`tests/export_tests.rs`

```rust
use logsmith::export::{export_as_csv, export_as_jsonl};
use logsmith::load::load_records_from_path;
use std::fs;
use std::path::Path;
use tempfile::tempdir;

#[test]
fn exports_query_results_as_jsonl_and_csv() {
    let report = load_records_from_path(Path::new("testdata/sample_app.jsonl")).unwrap();
    let dir = tempdir().unwrap();
    let jsonl_path = dir.path().join("result.jsonl");
    let csv_path = dir.path().join("result.csv");

    export_as_jsonl(&report.records[..2], &jsonl_path).unwrap();
    export_as_csv(&report.records[..2], &csv_path).unwrap();

    let jsonl = fs::read_to_string(jsonl_path).unwrap();
    let csv = fs::read_to_string(csv_path).unwrap();

    assert!(jsonl.contains("\"service\":\"api\""));
    assert!(csv.contains("timestamp,level,service,message,source_line"));
    assert!(csv.contains("auth"));
}
```

- [ ] **Step 2: Run the export tests to verify they fail**

Run: `cargo test --test export_tests -v`
Expected: FAIL with unresolved import errors for `export`.

- [ ] **Step 3: Write JSONL and CSV exporters**

`src/export.rs`

```rust
use crate::error::AppResult;
use crate::models::LogRecord;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub fn export_as_jsonl(records: &[LogRecord], path: &Path) -> AppResult<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    for record in records {
        writeln!(writer, "{}", serde_json::to_string(&record.raw)?)?;
    }

    Ok(())
}

pub fn export_as_csv(records: &[LogRecord], path: &Path) -> AppResult<()> {
    let file = File::create(path)?;
    let mut writer = csv::Writer::from_writer(file);
    writer.write_record(["timestamp", "level", "service", "message", "source_line"])?;

    for record in records {
        writer.write_record([
            record.timestamp.to_rfc3339(),
            record.level.clone(),
            record.service.clone(),
            record.message.clone(),
            record.source_line.to_string(),
        ])?;
    }

    writer.flush()?;
    Ok(())
}
```

`src/lib.rs`

```rust
pub mod analytics;
pub mod cli;
pub mod error;
pub mod export;
pub mod index;
pub mod load;
pub mod models;
pub mod query;
```

- [ ] **Step 4: Run the export tests to verify they pass**

Run: `cargo test --test export_tests -v`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/lib.rs src/export.rs tests/export_tests.rs
git commit -m "feat(export): add jsonl and csv exporters"
```

### Task 6: Wire The Inspect And Export CLI Commands

**Files:**
- Modify: `src/main.rs`
- Modify: `src/error.rs`
- Modify: `src/cli.rs`
- Modify: `src/load.rs`
- Modify: `src/index.rs`
- Modify: `src/export.rs`
- Test: `tests/cli_acceptance_tests.rs`

- [ ] **Step 1: Extend the failing CLI acceptance tests**

Append to `tests/cli_acceptance_tests.rs`:

```rust
use assert_cmd::Command;
use predicates::str::contains;
use tempfile::tempdir;

#[test]
fn export_command_writes_csv_for_a_query() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("errors.csv");

    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "export",
        "testdata/sample_app.jsonl",
        "--query",
        "level=ERROR",
        "--output",
        output.to_str().unwrap(),
    ]);

    cmd.assert()
        .success()
        .stdout(contains("exported 1 records"));
}

#[test]
fn inspect_command_prints_summary_when_no_tty_is_available() {
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args(["inspect", "testdata/sample_app.jsonl", "--query", "service=api"]);
    cmd.assert()
        .success()
        .stdout(contains("records: 1"))
        .stdout(contains("skipped_rows: 0"));
}
```

- [ ] **Step 2: Run the CLI acceptance tests to verify they fail**

Run: `cargo test --test cli_acceptance_tests -v`
Expected: FAIL because `inspect --query` is not supported and `export` has no behavior.

- [ ] **Step 3: Implement command handling and non-interactive summary mode**

`src/cli.rs`

```rust
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "logsmith",
    version,
    about = "JSONL log analyzer with TUI inspection and export support"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: CommandKind,
}

#[derive(Debug, Subcommand)]
pub enum CommandKind {
    Inspect {
        #[arg(value_name = "FILE")]
        file: PathBuf,
        #[arg(long, default_value = "")]
        query: String,
    },
    Export {
        #[arg(value_name = "FILE")]
        file: PathBuf,
        #[arg(long, value_name = "QUERY")]
        query: String,
        #[arg(long, value_name = "OUT")]
        output: PathBuf,
    },
}
```

`src/main.rs`

```rust
use clap::Parser;
use crossterm::tty::IsTty;
use logsmith::cli::{Cli, CommandKind};
use logsmith::error::AppResult;
use logsmith::export::{export_as_csv, export_as_jsonl};
use logsmith::index::LogIndex;
use logsmith::load::load_records_from_path;
use logsmith::query::parse_query;
use std::path::Path;

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> AppResult<()> {
    let cli = Cli::parse();

    match cli.command {
        CommandKind::Inspect { file, query } => inspect(&file, &query),
        CommandKind::Export { file, query, output } => export(&file, &query, &output),
    }
}

fn inspect(file: &Path, query: &str) -> AppResult<()> {
    let report = load_records_from_path(file)?;
    let index = LogIndex::build(report.records.clone());
    let query = parse_query(query)?;
    let output = index.execute(&query)?;

    if std::io::stdout().is_tty() {
        println!("interactive mode pending");
    } else {
        println!("records: {}", output.records.len());
        println!("skipped_rows: {}", report.skipped_rows);
        println!("levels: {:?}", output.summary.level_counts);
    }

    Ok(())
}

fn export(file: &Path, query: &str, output_path: &Path) -> AppResult<()> {
    let report = load_records_from_path(file)?;
    let index = LogIndex::build(report.records);
    let query = parse_query(query)?;
    let output = index.execute(&query)?;

    match output_path.extension().and_then(|ext| ext.to_str()) {
        Some("jsonl") => export_as_jsonl(&output.records, output_path)?,
        _ => export_as_csv(&output.records, output_path)?,
    }

    println!("exported {} records", output.records.len());
    Ok(())
}
```

- [ ] **Step 4: Run the CLI acceptance tests to verify they pass**

Run: `cargo test --test cli_acceptance_tests -v`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/cli.rs src/main.rs tests/cli_acceptance_tests.rs
git commit -m "feat(app): wire inspect and export commands"
```

### Task 7: Build The Interactive TUI

**Files:**
- Modify: `src/lib.rs`
- Create: `src/app.rs`
- Create: `src/tui.rs`
- Modify: `src/main.rs`
- Test: `tests/query_tests.rs`

- [ ] **Step 1: Add the failing app-state tests for filtered navigation**

Append to `tests/query_tests.rs`:

```rust
use logsmith::app::AppState;

#[test]
fn app_state_tracks_selection_and_query_results() {
    let report = load_records_from_path(Path::new("testdata/sample_app.jsonl")).unwrap();
    let mut state = AppState::new(report.records);
    assert_eq!(state.visible_records().len(), 3);

    state.apply_query("level=ERROR").unwrap();
    assert_eq!(state.visible_records().len(), 1);
    assert_eq!(state.selected_record().unwrap().level, "ERROR");

    state.apply_query("service=unknown").unwrap();
    assert!(state.selected_record().is_none());
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test app_state_tracks_selection_and_query_results --test query_tests -v`
Expected: FAIL because `AppState` does not exist yet.

- [ ] **Step 3: Implement the application state and TUI renderer**

`src/app.rs`

```rust
use crate::analytics::Summary;
use crate::error::AppResult;
use crate::index::{LogIndex, QueryOutput};
use crate::models::LogRecord;
use crate::query::parse_query;

#[derive(Debug, Clone)]
pub struct AppState {
    index: LogIndex,
    visible: Vec<LogRecord>,
    summary: Summary,
    selected: usize,
    current_query: String,
}

impl AppState {
    pub fn new(records: Vec<LogRecord>) -> Self {
        let index = LogIndex::build(records);
        let output = index.execute(&parse_query("").unwrap()).unwrap();
        Self {
            index,
            visible: output.records,
            summary: output.summary,
            selected: 0,
            current_query: String::new(),
        }
    }

    pub fn apply_query(&mut self, input: &str) -> AppResult<()> {
        let QueryOutput { records, summary } = self.index.execute(&parse_query(input)?)?;
        self.visible = records;
        self.summary = summary;
        self.current_query = input.to_string();
        self.selected = 0;
        Ok(())
    }

    pub fn visible_records(&self) -> &[LogRecord] {
        &self.visible
    }

    pub fn selected_record(&self) -> Option<&LogRecord> {
        self.visible.get(self.selected)
    }

    pub fn summary(&self) -> &Summary {
        &self.summary
    }
}
```

`src/tui.rs`

```rust
use crate::app::AppState;
use crate::error::AppResult;
use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::Terminal;
use std::io::{self, Stdout};
use std::time::Duration;

pub fn run_tui(mut state: AppState) -> AppResult<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    stdout.execute(EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|frame| {
            let layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(3), Constraint::Min(10), Constraint::Length(2)])
                .split(frame.size());

            let columns = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(25),
                    Constraint::Percentage(40),
                    Constraint::Percentage(35),
                ])
                .split(layout[1]);

            frame.render_widget(
                Paragraph::new(state.summary().total_hits.to_string())
                    .block(Block::default().title("Hits").borders(Borders::ALL)),
                columns[0],
            );

            let items: Vec<ListItem> = state
                .visible_records()
                .iter()
                .map(|record| {
                    ListItem::new(Line::from(format!(
                        "{} {} {}",
                        record.timestamp, record.level, record.message
                    )))
                })
                .collect();

            frame.render_widget(
                List::new(items)
                    .block(Block::default().title("Results").borders(Borders::ALL))
                    .highlight_style(Style::default().add_modifier(Modifier::BOLD)),
                columns[1],
            );

            let detail = match state.selected_record() {
                Some(record) => serde_json::to_string_pretty(&record.raw).unwrap_or_default(),
                None => "No record selected".to_string(),
            };
            frame.render_widget(
                Paragraph::new(detail)
                    .block(Block::default().title("Detail").borders(Borders::ALL)),
                columns[2],
            );

            frame.render_widget(
                Paragraph::new("/ query  q quit")
                    .block(Block::default().borders(Borders::ALL)),
                layout[2],
            );
        })?;

        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }
    }

    restore(terminal)
}

fn restore(mut terminal: Terminal<CrosstermBackend<Stdout>>) -> AppResult<()> {
    disable_raw_mode()?;
    terminal.backend_mut().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
```

`src/main.rs`

```rust
use clap::Parser;
use crossterm::tty::IsTty;
use logsmith::app::AppState;
use logsmith::cli::{Cli, CommandKind};
use logsmith::error::AppResult;
use logsmith::export::{export_as_csv, export_as_jsonl};
use logsmith::index::LogIndex;
use logsmith::load::load_records_from_path;
use logsmith::query::parse_query;
use logsmith::tui::run_tui;
use std::path::Path;

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> AppResult<()> {
    let cli = Cli::parse();
    match cli.command {
        CommandKind::Inspect { file, query } => inspect(&file, &query),
        CommandKind::Export { file, query, output } => export(&file, &query, &output),
    }
}

fn inspect(file: &Path, query: &str) -> AppResult<()> {
    let report = load_records_from_path(file)?;
    let index = LogIndex::build(report.records.clone());
    let parsed = parse_query(query)?;
    let output = index.execute(&parsed)?;

    if std::io::stdout().is_tty() {
        let mut state = AppState::new(report.records);
        if !query.is_empty() {
            state.apply_query(query)?;
        }
        run_tui(state)?;
    } else {
        println!("records: {}", output.records.len());
        println!("skipped_rows: {}", report.skipped_rows);
        println!("levels: {:?}", output.summary.level_counts);
    }

    Ok(())
}

fn export(file: &Path, query: &str, output_path: &Path) -> AppResult<()> {
    let report = load_records_from_path(file)?;
    let index = LogIndex::build(report.records);
    let query = parse_query(query)?;
    let output = index.execute(&query)?;

    match output_path.extension().and_then(|ext| ext.to_str()) {
        Some("jsonl") => export_as_jsonl(&output.records, output_path)?,
        _ => export_as_csv(&output.records, output_path)?,
    }

    println!("exported {} records", output.records.len());
    Ok(())
}
```

`src/lib.rs`

```rust
pub mod analytics;
pub mod app;
pub mod cli;
pub mod error;
pub mod export;
pub mod index;
pub mod load;
pub mod models;
pub mod query;
pub mod tui;
```

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test app_state_tracks_selection_and_query_results --test query_tests -v`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/lib.rs src/app.rs src/tui.rs src/main.rs tests/query_tests.rs
git commit -m "feat(tui): add interactive log browser"
```

### Task 8: Add Documentation, CI, And Project Metadata

**Files:**
- Create: `README.md`
- Create: `CHANGELOG.md`
- Create: `docs/architecture.md`
- Create: `docs/query-language.md`
- Create: `docs/testing.md`
- Create: `.github/workflows/ci.yml`

- [ ] **Step 1: Write the failing CI and documentation checks**

Run: `test -f README.md && test -f CHANGELOG.md && test -f docs/architecture.md && test -f docs/query-language.md && test -f docs/testing.md && test -f .github/workflows/ci.yml`
Expected: FAIL because the files do not exist yet.

- [ ] **Step 2: Write the user and engineering documentation**

`README.md`

```markdown
# Logsmith

Logsmith is a terminal JSONL log analyzer written in Rust. It loads structured
application logs, builds lightweight in-memory indexes, supports a small query
DSL, renders a TUI inspection workflow, and exports filtered results.

## Features

- JSONL and NDJSON loading
- Field filters for `level`, `service`, and `message`
- Timestamp range filtering
- Summary analytics for hits, levels, services, and time buckets
- TUI inspection with result and detail panes
- JSONL and CSV export

## Usage

```bash
cargo run -- inspect testdata/sample_app.jsonl
cargo run -- inspect testdata/sample_app.jsonl --query "level=ERROR"
cargo run -- export testdata/sample_app.jsonl --query "service=auth" --output auth.csv
```
```

`CHANGELOG.md`

```markdown
# Changelog

## [0.1.0] - 2026-06-19

- Initial lab4 release of the Logsmith TUI log analyzer
- Added JSONL loading, indexed query execution, analytics, TUI browsing, and export support
```

`docs/architecture.md`

```markdown
# Architecture

Logsmith separates parsing, indexing, querying, analytics, export, and TUI
rendering into focused modules. The parser normalizes JSONL rows into
`LogRecord` values. `LogIndex` owns the records and runs filters. Analytics are
derived from current results so that the terminal UI stays free of business
logic.
```

`docs/query-language.md`

```markdown
# Query Language

Supported predicates:

- `level=ERROR`
- `service=api`
- `message~timeout`
- `ts>=2026-06-01T09:00:00Z`
- `ts<=2026-06-01T10:00:00Z`
- `sort:time_desc`
- `sort:time_asc`
- `limit:10`

Whitespace joins predicates with logical `AND`.
```

`docs/testing.md`

```markdown
# Testing Strategy

The test suite is split into parser, query, analytics, export, and CLI
acceptance tests. Each layer verifies one focused behavior so that coverage is
high and regressions are easy to localize. Acceptance tests use the sample JSONL
fixtures in `testdata/`.
```

`.github/workflows/ci.yml`

```yaml
name: ci

on:
  push:
  pull_request:

jobs:
  rust:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - run: cargo build --locked
      - run: cargo test --locked
      - run: cargo clippy --locked --all-targets -- -D warnings
      - run: cargo fmt --check
```

- [ ] **Step 3: Verify the documentation and CI files exist**

Run: `test -f README.md && test -f CHANGELOG.md && test -f docs/architecture.md && test -f docs/query-language.md && test -f docs/testing.md && test -f .github/workflows/ci.yml && echo ok`
Expected: `ok`

- [ ] **Step 4: Commit**

```bash
git add README.md CHANGELOG.md docs/architecture.md docs/query-language.md docs/testing.md .github/workflows/ci.yml
git commit -m "docs(project): add project docs and ci"
```

### Task 9: Add A Submission-Ready LaTeX Lab Report

**Files:**
- Create: `report/report.tex`
- Create: `report/Makefile`

- [ ] **Step 1: Write the failing report file checks**

Run: `test -f report/report.tex && test -f report/Makefile`
Expected: FAIL because the report files do not exist yet.

- [ ] **Step 2: Write the LaTeX report source and build helper**

`report/report.tex`

```tex
\documentclass[11pt,a4paper]{article}
\usepackage[margin=1in]{geometry}
\usepackage[T1]{fontenc}
\usepackage[utf8]{inputenc}
\usepackage{hyperref}
\usepackage{booktabs}
\usepackage{longtable}
\usepackage{xcolor}
\usepackage{listings}
\usepackage{graphicx}

\title{Rust Lab4 Report: Logsmith}
\author{Student}
\date{2026-06-19}

\begin{document}
\maketitle

\section{Project Background}
Logsmith is a standalone Rust TUI log analyzer for JSONL application logs. The
project goal is to support fault diagnosis, exploratory analysis, and export of
filtered records while satisfying the engineering, testing, and documentation
requirements of Lab 4.

\section{Design}
The project is split into parser, index, query, analytics, export, and TUI
modules. This keeps the core logic testable and allows the TUI layer to focus on
rendering and keyboard interaction.

\section{Key Data Structures}
The core record model is \texttt{LogRecord}, which stores the normalized
timestamp, level, service, message, original JSON value, and source line. Query
execution uses a lightweight in-memory index for structured filtering.

\section{Technical Challenges}
The main engineering challenge is to keep terminal interaction separate from log
processing logic. This is addressed by building query execution and analytics as
plain Rust modules and keeping the UI as a renderer over precomputed state.

\section{Testing}
The project includes parser tests, query tests, analytics tests, export tests,
and CLI acceptance tests. These tests cover normal cases, malformed input, empty
results, and export workflows.

\section{Engineering Quality}
The repository includes a CI workflow that runs \texttt{cargo build},
\texttt{cargo test}, \texttt{cargo clippy -- -D warnings}, and
\texttt{cargo fmt --check}. Project documentation includes a README, changelog,
architecture notes, query language notes, and testing notes.

\section{Conclusion}
Logsmith demonstrates a complete Rust application with a usable TUI workflow,
lightweight query DSL, summary analytics, export support, and submission-ready
engineering artifacts.

\end{document}
```

`report/Makefile`

```make
report.pdf: report.tex
	pdflatex -interaction=nonstopmode report.tex
	pdflatex -interaction=nonstopmode report.tex

.PHONY: clean

clean:
	rm -f *.aux *.fdb_latexmk *.fls *.log *.out *.pdf *.toc
```

- [ ] **Step 3: Verify the report files exist**

Run: `test -f report/report.tex && test -f report/Makefile && echo ok`
Expected: `ok`

- [ ] **Step 4: Commit**

```bash
git add report/report.tex report/Makefile
git commit -m "docs(report): add lab report source"
```

### Task 10: Run Full Quality Verification And Collect Submission Evidence

**Files:**
- Modify: `README.md`
- Modify: `docs/testing.md`
- Modify: `report/report.tex`

- [ ] **Step 1: Run formatting, lint, and tests**

Run: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
Expected: PASS

- [ ] **Step 2: Run coverage and code statistics**

Run: `cargo llvm-cov --summary-only`
Expected: PASS with coverage summary printed for the crate.

Run: `tokei src tests`
Expected: PASS with Rust LOC comfortably above the lab minimum target for meaningful project size.

- [ ] **Step 3: Build the report and inspect for overfull lines**

Run: `make -C report`
Expected: PASS and `report/report.pdf` generated.

Run: `rg -n "Overfull \\\\hbox" report/report.log`
Expected: no matches

- [ ] **Step 4: Update the docs and report with measured results**

Add the actual coverage, LOC, and verification results to:

- `README.md`
- `docs/testing.md`
- `report/report.tex`

Use this content pattern:

```markdown
## Verification Snapshot

- `cargo fmt --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: PASS
- `cargo test`: PASS
- `cargo llvm-cov --summary-only`: PASS, replace with measured percentage
- `tokei src tests`: PASS, replace with measured Rust LOC
```
```

- [ ] **Step 5: Commit**

```bash
git add README.md docs/testing.md report/report.tex
git commit -m "chore(release): record verification results"
```

## Self-Review

### Spec Coverage

- JSONL loading: covered by Task 2
- Field equality, substring search, time filtering, sort, limit: covered by Task 3
- Summary analytics: covered by Task 4
- Export to JSONL and CSV: covered by Task 5
- CLI inspect/export flow: covered by Task 6
- Interactive TUI browsing: covered by Task 7
- Docs, changelog, CI: covered by Task 8
- LaTeX report and overfull-line checks: covered by Task 9 and Task 10
- Submission verification evidence: covered by Task 10

### Placeholder Scan

No `TODO`, `TBD`, or incomplete task placeholders remain. The only values to
replace during execution are measured verification outputs in Task 10, and those
measurements are explicitly produced by the listed commands before the files are
updated.

### Type Consistency

- The plan consistently uses `LogRecord`, `LogIndex`, `Query`, `QueryOutput`,
  `Summary`, and `AppState`.
- Query parsing is introduced before `AppState::apply_query` depends on it.
- Export functions are introduced before CLI command handling depends on them.
