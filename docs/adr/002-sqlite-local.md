# ADR 002: Embedded SQLite database

Date: 2026-12-03
Status: Accepted

## Decision

Use SQLite as the first local database, accessed from the separate `openpharma-core` Rust crate through `rusqlite` with its bundled SQLite build. Enable foreign keys on every connection and apply schema changes through versioned SQL migrations.

## Rationale

- The desktop app needs an embedded database that works without a database server or separate installation.
- SQLite keeps packaging and resource use small for a modest machine. The data model is relational, so it preserves source records, multiple observations, and typed relationships without introducing a graph server.
- SQLite supports the transactional integrity needed by imports. Its FTS5 extension can serve future local text search; no specialized database is justified yet.
- PostgreSQL would add distribution and maintenance cost without a present requirement that SQLite cannot meet. Revisit only if a concrete workload or extension demonstrates that need.

## Consequences

- Schema changes must be versioned and tested from an empty database.
- Keep database access in the reusable Rust core, not in Svelte components.
- Benchmark large real snapshots before setting production import or search expectations.
