use assert_cmd::Command;
use predicates::str::contains;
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
    cmd.args(["inspect", "testdata/sample_app.jsonl", "--query", "service=api"]);
    cmd.assert()
        .success()
        .stdout(contains("records: 1"))
        .stdout(contains("skipped_rows: 0"));
}
