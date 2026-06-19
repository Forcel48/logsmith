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
