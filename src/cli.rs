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
