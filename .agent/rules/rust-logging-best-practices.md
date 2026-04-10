---
trigger: glob
globs: *.rs
---

# Rust Logging & Observability Best Practices

This document defines the logging standards for Rust-based agents. It prioritizes zero-cost abstractions, structured diagnostics, and asynchronous execution to ensure observability does not compromise performance.

## 1. Framework Selection: Tracing Ecosystem

- ALWAYS standardize on the tracing ecosystem for all asynchronous and synchronous codebases.

- DO use `#[tracing::instrument]` on async functions to automatically capture the Future lifecycle, entry/exit points, and arguments.

- NEVER use the legacy log crate or println! for application logic, as they lack context-aware spans and block execution.

- DO leverage tracing-subscribers to decouple log production from log consumption (JSON, stdout, or OTLP).

## 2. Structured Fields & Data Types

- DO use field-based structured logging instead of string interpolation.

- Bad: `info!("Processed {} records for user {}", count, id);`

- Good: `info!(records.count = %count, user.id = %id, "Processing complete");`

- ALWAYS use the `%` sigil for types implementing Display and `?` for Debug to ensure the most efficient serialization path.

- DO prefer primitive types (integers, booleans) over allocated strings for fields to minimize heap pressure in high-throughput paths.

- NEVER use `format!` inside a log macro; let the subscriber handle formatting to avoid unnecessary allocations.

## 3. Asynchronous & Non-Blocking Execution

- ALWAYS use `tracing-appender` for non-blocking writes to stdout or files to prevent logging from stalling the Tokio executor.

- DO initialize a WorkerGuard in the main entry point and ensure it persists for the process lifetime to guarantee that the final buffers are flushed during a shutdown.

- DO NOT perform blocking I/O (like synchronous file writes) within a tracing span if it is executed inside an async context.

## 4. Advanced Error Contextualization

- ALWAYS integrate anyhow or thiserror with tracing to capture full error chains.

- DO log errors only at the "boundary" (where they are handled or discarded) to prevent log duplication and "cascading error" noise.

- DO use `error!(error = %e, "Operation failed")` to capture the recursive source() chain of the error.

- ALWAYS use `tracing_error::ErrorLayer` to attach SpanTrace metadata to errors, allowing you to see exactly which spans were active when an error occurred.

## 5. Levels and Filtering Strategy

- ALWAYS follow the strict level definitions:

- TRACE: Register-level detail, lock acquisitions, or raw byte-streams.

- DEBUG: High-level logic decisions and internal state snapshots.

- INFO: Major lifecycle events (e.g., "Agent Online", "Deployment Finished").

- WARN: Degraded state or recoverable failures (e.g., "Retrying connection").

- ERROR: Critical failures requiring immediate intervention.

- DO use `RUST_LOG` environment variables to allow granular, per-module filtering (e.g., `RUST_LOG=warn,engine::core=debug`).

- DO implement `reload::Handle` to dynamically update log levels at runtime without restarting the agent process.

## 6. Zero-Cost Performance Optimization

- ALWAYS wrap expensive log-related calculations in a `tracing::enabled!` check to avoid processing data that will be filtered out.

- DO use the `max_level_trace` or `release_max_level_info` features in `Cargo.toml` to physically strip low-priority logging code from production binaries during compilation.

- ALWAYS ensure that `tracing::subscriber::set_global_default` is called only once at the very start of the application.

## 7. Span Lifecycle & Context

- DO use spans to represent units of work (e.g., a "Planning Cycle" or "HTTP Request") rather than just points in time.

- ALWAYS use `Span::current().record("field", &value)` to update metadata as an operation progresses (e.g., adding a job_id after it has been generated).

- NEVER use `span.enter()` manually in async code; use `instrument()` or `span.in_scope(|| ...)` to avoid span leakage across await points.

## 8. Security, PII, and Secrets

- NEVER derive Debug on structs containing credentials, private keys, or PII.

- ALWAYS use a wrapper type like secrecy::SecretString that overrides Debug and Display to prevent accidental leakage into logs.

- DO implement custom redaction layers if the agent handles sensitive user data that must be masked before reaching the aggregator.

## 9. Formatting & Exporting

- ALWAYS use `tracing_subscriber::fmt::json()` in production for compatibility with ELK, Datadog, or Honeycomb.

- DO use `tracing_subscriber::fmt::compact()` with terminal colors during local development for human readability.

- ALWAYS include a trace_id in the JSON output to enable distributed tracing across multiple Antigravity nodes.

## 10. Observability Convergence

- ALWAYS follow the rule: Logs for "Why" (discrete events) and Metrics for "How much" (aggregates).

- DO use `tracing-opentelemetry` to export spans as traces to an OTLP-compatible collector.

- ALWAYS set a global panic hook that logs panic messages and backtraces through the tracing subscriber before the process exits.

## 11. Tracing Data Locality & Lifetimes

- ALWAYS ensure that data passed to tracing macros is either 'static or passed by reference using the `%` or `?` sigils to avoid unnecessary clones.

- DO use `val` for high-performance recording of primitives to bypass the Value trait's dynamic dispatch where supported.

- NEVER capture large structs by value in instrument attributes; instead, capture specific IDs or reference fields.

## 12. Backpressure and Resilience

- ALWAYS configure a bounded channel for your non-blocking appenders to prevent memory exhaustion if the log consumer (disk/network) lags.

- DO define a "Lossy" policy for logs (dropping DEBUG/TRACE first) during high-load periods to protect the primary application's availability.

- NEVER allow logging failures to panic the main application thread; always use a fallback mechanism or silent failure for the logger itself.

## 13. Span Relationships and Parentage

- DO explicitly link disjointed tasks using `follows_from` when an operation is triggered by another but is not a direct child (e.g., background job processing).

- ALWAYS propagate the parent span explicitly when spawning new tasks via `tokio::spawn` if they are semantically part of the same transaction.

- DO NOT create deep nesting of spans (greater than 10 levels) as it creates significant overhead for trace visualization and storage.

## 14. Testing and Verification

- DO use `tracing-test` in your test suite to assert that specific logs or spans were emitted during unit tests.

- ALWAYS verify that your tracing initialization code works in a `#[test]` environment to avoid "silent" failures where logs disappear in CI.

- DO run performance benchmarks with logging enabled to quantify the actual overhead of your observability stack.