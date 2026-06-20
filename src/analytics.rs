//! Aggregation helpers for filtered log records.

use crate::models::LogRecord;
use chrono::{SecondsFormat, Timelike};
use std::collections::BTreeMap;

/// Time bucket size used when grouping log records into a histogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeBucket {
    /// Group records by minute.
    Minute,
    /// Group records by hour.
    Hour,
}

/// Aggregated summary for a filtered log result set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Total number of matched records.
    pub total_hits: usize,
    /// Number of records per log level.
    pub level_counts: BTreeMap<String, usize>,
    /// Number of records per service name.
    pub service_counts: BTreeMap<String, usize>,
    /// Number of records per normalized timestamp bucket.
    pub time_histogram: BTreeMap<String, usize>,
}

/// Compute grouped analytics for the provided records.
pub fn compute_summary(records: &[LogRecord], bucket: TimeBucket) -> Summary {
    let mut level_counts = BTreeMap::new();
    let mut service_counts = BTreeMap::new();
    let mut time_histogram = BTreeMap::new();

    for record in records {
        *level_counts.entry(record.level.clone()).or_insert(0) += 1;
        *service_counts.entry(record.service.clone()).or_insert(0) += 1;

        let bucket_timestamp = match bucket {
            TimeBucket::Minute => record
                .timestamp
                .with_second(0)
                .expect("valid second")
                .to_rfc3339_opts(SecondsFormat::Secs, true),
            TimeBucket::Hour => record
                .timestamp
                .with_minute(0)
                .expect("valid minute")
                .with_second(0)
                .expect("valid second")
                .to_rfc3339_opts(SecondsFormat::Secs, true),
        };

        *time_histogram.entry(bucket_timestamp).or_insert(0) += 1;
    }

    Summary {
        total_hits: records.len(),
        level_counts,
        service_counts,
        time_histogram,
    }
}
