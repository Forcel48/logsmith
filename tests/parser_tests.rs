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
