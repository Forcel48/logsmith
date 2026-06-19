use clap::Parser;
use crossterm::tty::IsTty;
use logsmith::analytics::{TimeBucket, compute_summary};
use logsmith::app::AppState;
use logsmith::cli::Cli;
use logsmith::cli::CommandKind;
use logsmith::error::AppResult;
use logsmith::export::{export_as_csv, export_as_jsonl};
use logsmith::index::LogIndex;
use logsmith::load::load_records_from_path;
use logsmith::query::parse_query;
use logsmith::tui::run_tui;
use std::path::Path;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> AppResult<()> {
    let cli = Cli::parse();

    match cli.command {
        CommandKind::Inspect { file, query } => inspect(&file, &query),
        CommandKind::Export {
            file,
            query,
            output,
        } => export(&file, &query, &output),
    }
}

fn inspect(file: &Path, query: &str) -> AppResult<()> {
    let report = load_records_from_path(file)?;
    let index = LogIndex::build(report.records.clone());
    let parsed_query = parse_query(query)?;
    let records = index.execute(&parsed_query)?;
    let summary = compute_summary(&records, TimeBucket::Hour);

    if std::io::stdout().is_tty() {
        let mut state = AppState::new(report.records);
        if !query.is_empty() {
            state.apply_query(query)?;
        }
        run_tui(state)?;
    } else {
        println!("records: {}", records.len());
        println!("skipped_rows: {}", report.skipped_rows);
        println!("levels: {:?}", summary.level_counts);
    }

    Ok(())
}

fn export(file: &Path, query: &str, output_path: &Path) -> AppResult<()> {
    let report = load_records_from_path(file)?;
    let index = LogIndex::build(report.records);
    let query = parse_query(query)?;
    let records = index.execute(&query)?;

    match output_path.extension().and_then(|ext| ext.to_str()) {
        Some("jsonl") => export_as_jsonl(&records, output_path)?,
        _ => export_as_csv(&records, output_path)?,
    }

    println!("exported {} records", records.len());
    Ok(())
}
