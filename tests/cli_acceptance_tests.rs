use assert_cmd::Command;
use predicates::str::contains;
use std::fs;
use std::path::PathBuf;
use tempfile::tempdir;

#[test]
fn help_prints_usage_and_subcommands() {
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicates::str::contains("JSONL log analyzer"))
        .stdout(predicates::str::contains("inspect"))
        .stdout(predicates::str::contains("export"));
}

#[test]
fn export_command_writes_csv_for_a_query() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("errors.csv");

    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "export",
        "testdata/sample_app.jsonl",
        "--query",
        "level=ERROR",
        "--output",
        output.to_str().unwrap(),
    ]);

    cmd.assert()
        .success()
        .stdout(contains("exported 1 records"));
}

#[test]
fn inspect_command_prints_summary_when_no_tty_is_available() {
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "inspect",
        "testdata/sample_app.jsonl",
        "--query",
        "service=api",
    ]);
    cmd.assert()
        .success()
        .stdout(contains("records: 1"))
        .stdout(contains("skipped_rows: 0"));
}

fn run_export_command(fixture: &str, query: &str, extension: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let output = dir.path().join(format!("result.{extension}"));

    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "export",
        fixture,
        "--query",
        query,
        "--output",
        output.to_str().unwrap(),
    ]);
    cmd.assert().success();

    (dir, output)
}

#[test]
fn inspect_without_query_reports_all_records() {
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args(["inspect", "testdata/sample_app.jsonl"]);
    cmd.assert()
        .success()
        .stdout(contains("records: 3"))
        .stdout(contains("skipped_rows: 0"));
}

#[test]
fn inspect_malformed_file_reports_skipped_rows() {
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args(["inspect", "testdata/sample_malformed.jsonl"]);
    cmd.assert()
        .success()
        .stdout(contains("records: 2"))
        .stdout(contains("skipped_rows: 3"));
}

#[test]
fn export_service_api_to_csv_contains_only_api_record() {
    let (_dir, output) = run_export_command("testdata/sample_app.jsonl", "service=api", "csv");
    let csv = fs::read_to_string(output).unwrap();
    assert!(csv.contains("INFO,api,request accepted"));
    assert!(!csv.contains("auth"));
}

#[test]
fn export_service_auth_to_csv_contains_auth_record() {
    let (_dir, output) = run_export_command("testdata/sample_app.jsonl", "service=auth", "csv");
    let csv = fs::read_to_string(output).unwrap();
    assert!(csv.contains("ERROR,auth,token validation failed"));
}

#[test]
fn export_contains_filter_is_case_insensitive() {
    let (_dir, output) = run_export_command("testdata/sample_app.jsonl", "message~REQUEST", "csv");
    let csv = fs::read_to_string(output).unwrap();
    assert!(csv.contains("INFO,api,request accepted"));
}

#[test]
fn export_time_lower_bound_includes_later_rows() {
    let (_dir, output) = run_export_command(
        "testdata/sample_app.jsonl",
        "ts>=2026-06-01T09:01:00Z",
        "csv",
    );
    let csv = fs::read_to_string(output).unwrap();
    assert_eq!(csv.lines().count(), 3);
}

#[test]
fn export_time_upper_bound_includes_earlier_rows_only() {
    let (_dir, output) = run_export_command(
        "testdata/sample_app.jsonl",
        "ts<=2026-06-01T09:01:05Z",
        "csv",
    );
    let csv = fs::read_to_string(output).unwrap();
    assert_eq!(csv.lines().count(), 3);
}

#[test]
fn export_time_range_narrows_to_one_row() {
    let (_dir, output) = run_export_command(
        "testdata/sample_app.jsonl",
        "ts>=2026-06-01T09:00:30Z ts<=2026-06-01T09:02:00Z",
        "csv",
    );
    let csv = fs::read_to_string(output).unwrap();
    assert_eq!(csv.lines().count(), 2);
    assert!(csv.contains("ERROR,auth,token validation failed"));
}

#[test]
fn export_limit_one_keeps_single_record() {
    let (_dir, output) = run_export_command("testdata/sample_app.jsonl", "limit:1", "csv");
    let csv = fs::read_to_string(output).unwrap();
    assert_eq!(csv.lines().count(), 2);
}

#[test]
fn export_sort_time_asc_orders_oldest_first() {
    let (_dir, output) = run_export_command("testdata/sample_app.jsonl", "sort:time_asc", "csv");
    let csv = fs::read_to_string(output).unwrap();
    let first_data_row = csv.lines().nth(1).unwrap();
    assert!(first_data_row.contains("2026-06-01T09:00:00+00:00,INFO,api"));
}

#[test]
fn export_sort_time_desc_orders_newest_first() {
    let (_dir, output) = run_export_command("testdata/sample_app.jsonl", "sort:time_desc", "csv");
    let csv = fs::read_to_string(output).unwrap();
    let first_data_row = csv.lines().nth(1).unwrap();
    assert!(first_data_row.contains("2026-06-01T09:03:11+00:00,WARN,billing"));
}

#[test]
fn export_jsonl_extension_keeps_raw_fields() {
    let (_dir, output) = run_export_command("testdata/sample_app.jsonl", "service=auth", "jsonl");
    let jsonl = fs::read_to_string(output).unwrap();
    assert!(jsonl.contains("\"request_id\":\"r-101\""));
    assert!(jsonl.contains("\"user_id\":\"u-77\""));
}

#[test]
fn export_empty_result_still_writes_header() {
    let (_dir, output) = run_export_command("testdata/sample_app.jsonl", "service=unknown", "csv");
    let csv = fs::read_to_string(output).unwrap();
    assert_eq!(csv.lines().count(), 1);
}

#[test]
fn export_invalid_field_query_fails() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("bad.csv");
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "export",
        "testdata/sample_app.jsonl",
        "--query",
        "unknown=value",
        "--output",
        output.to_str().unwrap(),
    ]);
    cmd.assert()
        .failure()
        .stderr(contains("unsupported field: unknown"));
}

#[test]
fn export_invalid_timestamp_query_fails() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("bad.csv");
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "export",
        "testdata/sample_app.jsonl",
        "--query",
        "ts>=oops",
        "--output",
        output.to_str().unwrap(),
    ]);
    cmd.assert()
        .failure()
        .stderr(contains("invalid timestamp: oops"));
}

#[test]
fn export_invalid_limit_query_fails() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("bad.csv");
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "export",
        "testdata/sample_app.jsonl",
        "--query",
        "limit:abc",
        "--output",
        output.to_str().unwrap(),
    ]);
    cmd.assert()
        .failure()
        .stderr(contains("invalid limit: abc"));
}

#[test]
fn export_invalid_sort_query_fails() {
    let dir = tempdir().unwrap();
    let output = dir.path().join("bad.csv");
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "export",
        "testdata/sample_app.jsonl",
        "--query",
        "sort:nope",
        "--output",
        output.to_str().unwrap(),
    ]);
    cmd.assert()
        .failure()
        .stderr(contains("unsupported sort: nope"));
}

#[test]
fn inspect_invalid_field_query_fails() {
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "inspect",
        "testdata/sample_app.jsonl",
        "--query",
        "unknown=value",
    ]);
    cmd.assert()
        .failure()
        .stderr(contains("unsupported field: unknown"));
}

#[test]
fn inspect_invalid_timestamp_query_fails() {
    let mut cmd = Command::cargo_bin("logsmith").unwrap();
    cmd.args([
        "inspect",
        "testdata/sample_app.jsonl",
        "--query",
        "ts>=oops",
    ]);
    cmd.assert()
        .failure()
        .stderr(contains("invalid timestamp: oops"));
}

#[test]
fn export_malformed_fixture_warn_filter_returns_one_row() {
    let (_dir, output) = run_export_command("testdata/sample_malformed.jsonl", "level=WARN", "csv");
    let csv = fs::read_to_string(output).unwrap();
    assert_eq!(csv.lines().count(), 2);
    assert!(csv.contains("WARN,api,retrying"));
}

#[test]
fn export_level_filter_is_case_sensitive() {
    let (_dir, output) = run_export_command("testdata/sample_app.jsonl", "level=error", "csv");
    let csv = fs::read_to_string(output).unwrap();
    assert_eq!(csv.lines().count(), 1);
}

#[test]
fn export_message_substring_matches_middle_of_text() {
    let (_dir, output) =
        run_export_command("testdata/sample_app.jsonl", "message~validation", "csv");
    let csv = fs::read_to_string(output).unwrap();
    assert!(csv.contains("ERROR,auth,token validation failed"));
}
