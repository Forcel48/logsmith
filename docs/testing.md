# Testing Strategy

The test suite is split into parser, query, analytics, export, and CLI
acceptance tests.

- `parser_tests`: validates valid-record loading, skipped malformed rows, and
  source line tracking.
- `query_tests`: validates query parsing, structured filtering, and `AppState`
  behavior after applying queries.
- `analytics_tests`: validates grouped statistics and time bucket summaries.
- `export_tests`: validates JSONL and CSV export output.
- `cli_acceptance_tests`: validates help text, filtered exports, and non-TTY
  summary mode.

This layout keeps each test file focused on one layer while still covering the
main user workflows end to end.

## Current Results

- Total automated tests: `42`
- CLI acceptance tests: `25`
- `cargo test`: PASS
- `cargo llvm-cov --summary-only`: `75.66%` region coverage
- `tokei src`: `939` Rust code lines
- `tokei src tests`: `1298` Rust code lines
- `rust-code-analysis-cli`: ACC `3.43` across `61` functions
- Public rustdoc coverage: `30/30` documented public items

## Reproduction Commands

Install the complexity tool in a fresh environment with:

```bash
cargo install rust-code-analysis-cli --locked
```

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo llvm-cov --summary-only
tokei src
tokei src tests
rust-code-analysis-cli -p src -m -O json --pr | jq -s '([.[] | .. | objects | select(.kind? == "function") | .metrics.cyclomatic.sum]) as $values | {functions: ($values | length), acc: (($values | add) / ($values | length)), min: ($values | min), max: ($values | max)}'
```
