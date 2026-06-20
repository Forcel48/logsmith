# Logsmith

Logsmith is a terminal JSONL log analyzer written in Rust. It loads structured
application logs, builds lightweight in-memory indexes, supports a small query
DSL, renders a TUI inspection workflow, and exports filtered results.

## Features

- JSONL and NDJSON loading
- Field filters for `level`, `service`, and `message`
- Timestamp range filtering
- Summary analytics for hits, levels, services, and time buckets
- TUI inspection with query input, result browsing, and detail panes
- JSONL and CSV export

## Usage

```bash
cargo run -- inspect testdata/sample_app.jsonl
cargo run -- inspect testdata/sample_app.jsonl --query "level=ERROR"
cargo run -- export testdata/sample_app.jsonl --query "service=auth" --output auth.csv
```

## CLI Arguments

- `inspect <FILE>`: load a JSONL or NDJSON file and open the TUI when stdout is a
  TTY; otherwise print a summary snapshot.
- `inspect --query "<expr>"`: apply a query expression before rendering results.
- `export <FILE> --query "<expr>" --output <PATH>`: export the filtered result
  set to `.csv` or `.jsonl` depending on the output file extension.

## Query Language

- `level=ERROR`
- `service=api`
- `message~timeout`
- `ts>=2026-06-01T09:00:00Z`
- `ts<=2026-06-01T10:00:00Z`
- `sort:time_desc`
- `sort:time_asc`
- `limit:10`

Whitespace joins predicates with logical `AND`.

## Development

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

## Verification Snapshot

- `cargo fmt --check`: PASS
- `cargo clippy --all-targets -- -D warnings`: PASS
- `cargo test`: PASS with `42` tests
- `cargo llvm-cov --summary-only`: PASS with `75.66%` region coverage
- `tokei src`: `939` Rust code lines
- `tokei src tests`: `1298` Rust code lines
- `rust-code-analysis-cli`: ACC `3.43` across `61` functions
- Public rustdoc coverage: `30/30` documented public items
- Acceptance tests: `25`
