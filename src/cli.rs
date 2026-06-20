//! Command-line interface definitions for the Logsmith binary.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "logsmith",
    version,
    about = "JSONL log analyzer with TUI inspection and export support"
)]
/// Top-level CLI arguments for the `logsmith` executable.
pub struct Cli {
    /// Selected subcommand and its arguments.
    #[command(subcommand)]
    pub command: CommandKind,
}

/// Supported top-level commands for inspection and export workflows.
#[derive(Debug, Subcommand)]
pub enum CommandKind {
    /// Inspect one log file in the TUI or print a summary when no TTY is available.
    Inspect {
        /// Path to the JSONL or NDJSON input file.
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// Optional query expression applied before rendering results.
        #[arg(long, default_value = "")]
        query: String,
    },
    /// Export filtered records to CSV or JSONL.
    Export {
        /// Path to the JSONL or NDJSON input file.
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// Query expression used to filter the exported record set.
        #[arg(long, value_name = "QUERY")]
        query: String,
        /// Output file path whose extension selects the export format.
        #[arg(long, value_name = "OUT")]
        output: PathBuf,
    },
}
