---
trigger: glob
globs: *.rs
---

# Rust Database Best Practices

This document outlines database best practices, specifically optimized for PostgreSQL and a Rust backend, to be strictly followed when generating, optimizing, migrating or working on database architecture.

## 1. Schema Design & Data Types

- **DO** use `snake_case` for all table names, column names, and indexes to maintain PostgreSQL standards without requiring double quotes.

- **DO** use `TIMESTAMPTZ` (timestamp with time zone) instead of `TIMESTAMP` to ensure all dates and times are universally trackable and timezone-aware.

- **DO** use `UUID` (v4 or v7) for primary keys in distributed systems or where ID obfuscation is required, rather than auto-incrementing integers.

- **DO** use `TEXT` instead of `VARCHAR(n)` unless there is a strict business rule enforcing a length limit.

- **DO** leverage `JSONB` for unstructured or highly variable data.

- **DO NOT** use it as a substitute for proper relational modeling when schemas are known.

- **DO** enforce data integrity at the database level using `CHECK` constraints, `NOT NULL`, and `FOREIGN KEY` constraints.

## 2. Indexing Strategy

- **DO** create indexes on columns frequently used in `WHERE`, `JOIN`, and `ORDER BY` clauses.

- **DO** utilize Partial Indexes (e.g., `CREATE INDEX idx_active_users ON users (id) WHERE active = true;`) to save space and improve performance on frequently filtered subsets.

- **DO** use GIN indexes for `JSONB` columns or full-text search fields.

- **DO** order composite indexes correctly: columns with equality conditions (`=`) should come first, followed by columns with range conditions (`>`, `<`).

- **DO NOT** over-index. Maintain performance by periodically checking pg_stat_user_indexes.

## 3. Querying & Readability

- **DO** write readable SQL: capitalize SQL keywords (`SELECT`, `FROM`), use consistent indentation, and use clear table aliases (e.g., `users u`).

- **DO** use Common Table Expressions (CTEs / `WITH` clauses) instead of deeply nested subqueries.

- **DO** select explicitly required columns (e.g., `SELECT id, name`).

- **DO NOT** use `SELECT *`.

- **DO** prevent the N+1 query problem by using efficient `JOIN`s or data loaders when batching requests.

## 4. Security & Access Control

- **DO** enforce the Principle of Least Privilege. Create dedicated roles for different application services.

- **DO NOT** connect the application to the database using the default `postgres` superuser.

- **DO** implement Row-Level Security (RLS) in multi-tenant environments to ensure isolated access.

- **DO** use parameterized queries strictly to prevent SQL injection. Never concatenate raw strings.

- **DO** store passwords using secure hashing algorithms like bcrypt or argon2.

## 5. Migrations & Zero-Downtime Operations

- **DO** write migrations to be backward-compatible (e.g., add a column, backfill data, then drop the old column in a later release).

- **DO** use `CREATE INDEX CONCURRENTLY` when adding indexes to large tables in production.

- **DO** use a version-controlled migration tool to ensure schema state is reproducible.

## 6. Ledger Integrity & Audit Trails

- **DO** use append-only tables for transactional histories, balances, or order executions.

- **DO NOT** execute destructive `UPDATE` or `DELETE` operations on critical historical records.

- **DO** implement soft deletes (e.g., `deleted_at TIMESTAMPTZ`) for user accounts or active configurations rather than hard deletes, preserving referential integrity.

- **DO** include `created_at` and `updated_at` timestamps on all mutable tables, utilizing database triggers to automatically manage `updated_at`.

## 7. Time-Series & High-Volume Data

- **DO** use PostgreSQL's native declarative table partitioning (e.g., `PARTITION BY RANGE`) for high-volume chronological data like market ticks or persistent event logs.

- **DO** archive or drop historical partitions systematically when data falls outside the required retention window to maintain index performance.

## 8. Idempotency & Concurrency

- **DO** enforce idempotency for critical creation requests (like executing an order) by storing and validating an `idempotency_key` (`UUID`) within the database. This prevents duplicate processing during network retries.

- **DO** use `SELECT ... FOR UPDATE` to lock rows being read if they are about to be updated, preventing concurrent modification anomalies.

- **DO** wrap multi-step write operations in explicit transactions. State the required Transaction Isolation Level (`READ COMMITTED`, `REPEATABLE READ`, or `SERIALIZABLE`).

## 9. Rust Application Integration (sqlx)

- **DO** use `sqlx` to leverage compile-time checked SQL queries. Ensure schema mismatches are caught during `cargo build`.

- **DO** map exact-precision PostgreSQL types (`NUMERIC`, `DECIMAL`) directly to `rust_decimal` or `bigdecimal` crates in Rust.

- **DO NOT** map financial or exact-value data to `f32` or `f64` floats.

- **DO** map PostgreSQL's `TIMESTAMPTZ` explicitly to `chrono::DateTime<Utc>` or `time::OffsetDateTime` in Rust.

- **DO** define PostgreSQL custom `ENUM`s and map them directly to Rust enums using `sqlx::Type`.

- **DO** enforce TLS/SSL connections between the Rust backend and PostgreSQL using `rustls`, passing the `sslmode=require` or `sslmode=verify-full` flags.

- **DO** use `serde` and `serde_json` combined with `sqlx::types::Json` to automatically serialize and deserialize `JSONB` columns into strongly-typed Rust structs.

- **DO** match on `sqlx::Error::Database` to inspect `PgDatabaseError` codes (e.g., `23505` for unique constraint violations) and handle them gracefully in the application logic rather than panicking.

## 10. Connection Pooling & Resource Management

- **DO** use connection pooling at the Rust application layer via `sqlx::PgPool`.

- **DO** configure pool limits appropriately for your compute environment (e.g., setting strict limits on AWS ECS tasks or Lambda functions to prevent database connection exhaustion).

- **DO** use a connection pooler like PgBouncer in front of the database if the active connection count from the Rust workers scales aggressively.

- **DO** set `statement_timeout` and `idle_in_transaction_session_timeout` to kill hung queries.

## 11. Bulk Operations & Performance

- **DO** use PostgreSQL's UNNEST array function in combination with `sqlx` arrays to execute efficient bulk inserts/updates in a single query.

- **DO NOT** loop over `INSERT` statements in Rust.

- **DO** take advantage of `sqlx`'s default behavior of caching prepared statements to reduce parsing overhead on the database for frequently executed queries.

- **DO NOT** perform CPU-heavy operations or long-running external API calls while holding an active database transaction open in Rust. Release the transaction as quickly as possible.

## 12. Observability & Tracing

- **DO** integrate the tracing crate with `sqlx`. Enable `sqlx`'s logging features to capture slow queries, trace spans, and record execution times in production.

- **DO** inject tracing spans (e.g., `tracing::instrument`) into database repository methods to tie specific SQL queries back to the HTTP requests or background jobs that triggered them.

## 13. Automated Testing

- **DO** use `testcontainers-rs` to spin up isolated, ephemeral PostgreSQL Docker containers for running integration tests in Rust.

- **DO** run database migrations automatically against these test containers before executing `cargo test`.

## 14. Pagination & Data Fetching

- **DO** use Cursor-based (Keyset) Pagination for large datasets instead of `OFFSET` and `LIMIT`. Relying on `OFFSET` requires the database to scan and discard rows, which severely degrades performance on deeper pages.

- **DO** ensure the columns used for the pagination cursor are indexed and combined with a unique identifier (like `UUID`) to guarantee deterministic sorting and prevent skipped rows.

## 15. High Availability & Read/Write Splitting

- **DO** separate database connection pools in Rust for write operations (`PRIMARY`) and read operations (`REPLICA`) if you are operating a high-availability setup with read replicas.

- **DO** account for replica replication lag. Force read-after-write operations (e.g., fetching a user's profile immediately after they update it) to use the primary connection pool to ensure immediate consistency.

## 16. CI/CD & Migration Safety

- **DO** use a database linter (e.g., `squawk`) in your CI pipeline to catch problematic SQL migrations (like missing indexes on foreign keys, adding columns with default values that rewrite tables, or dropping tables without caution).

- **DO** run `cargo sqlx prepare --check` in CI. This guarantees that the checked-in `.sqlx` offline query cache perfectly matches the expected database schema at the time of the pull request.

## 17. Backup & Disaster Recovery (DR)

- **DO** configure Point-in-Time Recovery (PITR) using WAL (Write-Ahead Logging) archiving tools (e.g., `pgBackRest` or `WAL-G`) rather than relying solely on periodic `pg_dump` snapshots.

- **DO** periodically and automatically test restoring from backups in a staging or isolated environment to verify that your Recovery Time Objective (RTO) and Recovery Point Objective (RPO) SLAs can actually be met.