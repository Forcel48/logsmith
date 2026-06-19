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
