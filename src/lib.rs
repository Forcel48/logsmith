//! Logsmith core library for loading, querying, inspecting, and exporting JSONL logs.

/// Aggregation utilities for filtered log records.
pub mod analytics;
/// Interactive application state used by the TUI.
pub mod app;
/// Command-line argument definitions.
pub mod cli;
/// Shared error and result types.
pub mod error;
/// Exporters for filtered record sets.
pub mod export;
/// In-memory indexes and query execution.
pub mod index;
/// JSONL and NDJSON loading utilities.
pub mod load;
/// Data models shared across modules.
pub mod models;
/// Lightweight query language parsing.
pub mod query;
/// Terminal UI rendering and interaction loop.
pub mod tui;
