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
