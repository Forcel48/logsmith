# Query Language

Supported predicates:

- `level=ERROR`
- `service=api`
- `message~timeout`
- `ts>=2026-06-01T09:00:00Z`
- `ts<=2026-06-01T10:00:00Z`
- `sort:time_desc`
- `sort:time_asc`
- `limit:10`

Rules:

- Whitespace joins predicates with logical `AND`.
- Equality filters work on exact field values.
- `message~...` performs case-insensitive substring search.
- Unknown fields and malformed timestamps return user-visible query errors.
