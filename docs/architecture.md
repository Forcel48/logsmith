# Architecture

Logsmith separates parsing, indexing, querying, analytics, export, and TUI
rendering into focused modules.

- `load`: reads JSONL rows and normalizes them into `LogRecord` values.
- `index`: stores records and performs structured filtering over in-memory
  indexes for `level` and `service`.
- `query`: parses the lightweight DSL into typed predicates.
- `analytics`: computes hit counts and grouped summaries for the current result
  set.
- `export`: writes filtered results to JSONL or CSV files.
- `app` and `tui`: maintain interactive state and render the terminal
  experience.

This split keeps terminal rendering separate from core data processing so that
the main business logic remains easy to test.
