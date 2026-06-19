# TUI Log Analyzer Design

## 1. Project Overview

### 1.1 Topic

Build a standalone Rust project: a TUI log analysis and query tool for JSONL or
NDJSON application logs.

### 1.2 Goal

The tool should help users inspect structured application logs for fault
diagnosis and operational analysis. It must support loading logs, querying them,
aggregating them, exploring individual records, and exporting filtered results.

### 1.3 Why This Topic

- It is independent from the Git- and pack-related work in other labs.
- It has enough technical depth for a free-form Rust lab.
- It is practical, easy to demonstrate, and well aligned with the scoring
  metrics for testing, documentation, and engineering quality.

## 2. Scope

### 2.1 Supported Input

- Input format: JSONL or NDJSON files.
- Each line represents one log entry.
- Required fields for each valid entry:
  - `timestamp`
  - `level`
  - `service`
  - `message`
- Additional JSON fields are preserved and shown in the detail panel.

### 2.2 Core Use Cases

- Load a structured log file from disk.
- Filter logs by field equality.
- Search message text with case-insensitive substring matching.
- Restrict results to a time range.
- Sort and limit results.
- Inspect a selected record in detail.
- View summary analytics for the current result set.
- Export current query results to JSONL or CSV.

### 2.3 Out of Scope

- Free-form plain text parsing as the primary workflow.
- Distributed storage or remote ingestion.
- Persistent on-disk indexes.
- Full SQL support.
- Real-time streaming as the initial release target.

## 3. Product Definition

### 3.1 User-Facing Summary

The project is an indexed TUI log analyzer. It parses JSONL logs into a uniform
record model, builds lightweight in-memory indexes, lets the user execute a
small query DSL, and renders results in a multi-pane terminal interface.

### 3.2 Differentiation

This is not a generic grep wrapper. The product focus is:

- structured parsing
- indexed filtering
- interactive exploration
- built-in aggregation
- exportable filtered datasets

## 4. Architecture

The system is decomposed into five modules:

### 4.1 `parser`

Responsibilities:

- Read JSONL lines from a file.
- Parse each line into a validated `LogRecord`.
- Skip malformed rows while collecting load diagnostics.

### 4.2 `index`

Responsibilities:

- Store all parsed records.
- Build in-memory indexes for time, level, and service.
- Provide fast candidate sets for query execution and analytics.

### 4.3 `query`

Responsibilities:

- Parse a lightweight query DSL into a typed `Query`.
- Validate supported fields and operators.
- Report query syntax errors without crashing the program.

### 4.4 `analytics`

Responsibilities:

- Compute hit counts for the current result set.
- Aggregate level distribution.
- Aggregate service distribution.
- Build time-bucket histograms.

### 4.5 `tui`

Responsibilities:

- Render the interface.
- Manage keyboard navigation and focus switching.
- Show query results, summaries, and record details.
- Trigger exports and display status messages.

### 4.6 Data Flow

The expected flow is:

`log file -> parser -> record store -> indexes -> query execution -> analytics -> TUI render`

This layout keeps core logic independent from the interface so that the parser,
indexes, query engine, and analytics can be heavily unit tested.

## 5. Interface Design

### 5.1 Screen Layout

The TUI uses a `top bar + three columns + bottom status bar` structure.

- Top bar: query input
- Left pane: summary and facet statistics
- Center pane: filtered log list
- Right pane: selected log detail
- Bottom bar: status, diagnostics, and shortcuts

### 5.2 Interaction Model

Primary interactions:

- open a log file
- inspect the default view of recent logs
- enter a query
- browse filtered results
- inspect a single log entry
- export the current result set

### 5.3 Initial Shortcuts

- `/`: focus query input
- `Enter`: execute query
- `Esc`: leave query input or clear transient state
- `j` and `k`: move selection
- `g` and `G`: jump to first or last item
- `Tab`: switch pane focus
- `e`: export current result set
- `?`: open help
- `q`: quit

## 6. Query Language

### 6.1 Initial Grammar

The query language is intentionally small. Whitespace joins predicates with
logical `AND`.

Supported forms:

- `level=ERROR`
- `service=api`
- `message~timeout`
- `ts>=2026-06-01T00:00:00Z`
- `ts<=2026-06-01T23:59:59Z`
- `sort:time_desc`
- `sort:time_asc`
- `limit:100`

Example:

```text
level=ERROR service=api message~timeout
```

### 6.2 Design Rationale

- The syntax is easy to learn.
- It is simple to parse and test.
- It is expressive enough for the lab's target functionality.
- It leaves room for later extension without requiring a redesign.

## 7. Data Model

### 7.1 `LogRecord`

Each parsed entry is normalized into:

- `id: u64`
- `timestamp: DateTime<Utc>`
- `level: String`
- `service: String`
- `message: String`
- `raw: serde_json::Value`
- `source_line: usize`

### 7.2 `LogStore`

Responsibilities:

- store all parsed `LogRecord` values
- track file metadata and load summary
- expose immutable record access for indexing and rendering

### 7.3 `Query`

The typed query model contains:

- field predicates
- sort option
- result limit

Supported predicate families:

- equality
- contains
- timestamp lower bound
- timestamp upper bound

### 7.4 `QueryResult`

The result structure contains:

- matched record identifiers
- total hit count
- level distribution
- service distribution
- time histogram

## 8. Index Strategy

The project uses lightweight in-memory indexes.

### 8.1 Time Index

- A record ID list sorted by timestamp.
- Used for default ordering and time-range operations.

### 8.2 Field Indexes

- `HashMap<String, Vec<RecordId>>` for `level`
- `HashMap<String, Vec<RecordId>>` for `service`

### 8.3 Text Matching

- `message~keyword` is implemented as case-insensitive substring matching.
- It scans the current candidate set instead of building a full inverted index.

### 8.4 Rationale

This design gives enough technical depth to justify the project while keeping
the implementation stable, testable, and realistic for a course lab.

## 9. Analytics

The first release includes four analytics views:

- total hits
- level distribution
- service distribution
- time histogram by minute or hour

These summaries appear in the left pane and update with the active query.

## 10. Error Handling

### 10.1 Load-Time Behavior

- File missing or unreadable: fail fast with a clear error.
- Invalid JSON line: skip the row and increment bad-line diagnostics.
- Missing required fields: skip the row and increment bad-line diagnostics.
- Invalid timestamp: skip the row and increment bad-line diagnostics.

### 10.2 Query-Time Behavior

- Invalid syntax: show an error in the status bar.
- Unsupported field: show `unsupported field`.
- Invalid timestamp literal: show `invalid timestamp`.

### 10.3 Export Behavior

- Write failures: keep the session state and show an error.
- Exporting zero results: allow it and report the exported count.

## 11. Testing Strategy

The project uses three test layers:

### 11.1 Unit Tests

Targets:

- parser
- query parser
- filter executor
- analytics functions

### 11.2 Integration Tests

End-to-end flows:

- load sample JSONL
- run queries
- verify rendered state inputs or exported artifacts

### 11.3 Acceptance Tests

The project should include at least twenty acceptance-style tests covering:

- normal queries
- empty input files
- files containing only malformed rows
- malformed input
- empty result sets
- export behavior
- query errors

This structure is intended to make it realistic to reach the lab scoring targets
for test count and coverage.

## 12. Engineering Deliverables

The project should contain at least:

- `Cargo.toml`
- `src/`
- `tests/`
- `testdata/`
- `docs/`
- `README.md`
- `CHANGELOG.md`
- `.github/workflows/ci.yml`

The CI pipeline should run:

- `cargo build`
- `cargo test`
- `cargo clippy -- -D warnings`
- `cargo fmt --check`

## 13. Report Plan

The lab report will be written in LaTeX and should include:

1. project background and motivation
2. overall architecture
3. core data structures and query flow
4. TUI layout and interaction design
5. technical challenges and solutions
6. testing strategy and results
7. engineering quality and CI
8. conclusion and future improvements

Planned evidence for the report:

- architecture diagram
- query workflow diagram
- TUI screenshots
- build, test, clippy, and fmt results
- coverage summary
- code statistics summary

## 14. Success Criteria

The design is successful if the final project:

- is a standalone Rust project under `lab4`
- is independent from the previous lab workspaces
- compiles and runs correctly
- supports the defined JSONL log analysis workflow
- contains complete tests, docs, CI, and changelog
- includes a LaTeX report aligned with the actual implementation
- is ready for submission without requiring unplanned redesign
