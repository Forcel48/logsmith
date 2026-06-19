use assert_cmd::Command;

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
