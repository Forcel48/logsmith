use crate::error::AppResult;
use crate::models::LogRecord;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Export filtered records as JSONL while preserving the original JSON payload.
pub fn export_as_jsonl(records: &[LogRecord], path: &Path) -> AppResult<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    for record in records {
        writeln!(writer, "{}", serde_json::to_string(&record.raw)?)?;
    }

    Ok(())
}

/// Export filtered records as CSV with the core visible fields.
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
