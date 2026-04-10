---
trigger: glob
globs: *.rs
---

# Rust Error Handling Best Practices

This document outlines the architectural standards for error handling in Rust-based systems. It focuses on leveraging Rust's type system to create resilient, maintainable, and observable applications.

## 1. Zero-Cost Type Safety: Result and Option

- **DO** use the `Result<T, E>` type for all operations that can fail due to external factors.

- **DO** use `Option<T>` only for cases where the absence of a value is a valid, expected state, not an error condition.

- **DO** apply the `#[must_use]` attribute to functions returning `Result` to ensure callers don't accidentally ignore potential failures.

- **DO** consider defining a type alias for your crate's result: `type Result<T> = std::result::Result<T, MyError>;` to reduce boilerplate in internal modules.

## 2. Library vs. Application Errors

- **ALWAYS** use thiserror to define structured, domain-specific error enums for the Library Pattern (Exhaustive). Libraries should provide precise error types that allow callers to match on specific failure cases.

- **DO** use anyhow or eyre for high-level application logic (e.g., in main or CLI handlers) to implement the Application Pattern (Opaque). These crates simplify error propagation where the specific error type is less important than the context and backtrace.

- **DO NOT** use anyhow in public library APIs; it forces consumers into a specific error-handling ecosystem and obscures the contract of the function.

## 3. Designing Error Enums with thiserror

- **DO** derive Debug, Display, and Error for all error types using thiserror::Error.

- **DO** use the `#[from]` attribute for automatic conversion of underlying errors (e.g., `io::Error` to `MyError::Io`).

- **DO** keep error enums small and focused. If a module has too many error variants, consider splitting the module or the error type.

- **DO** provide helpful error messages via `#[error("...")]` that include relevant identifiers or states.

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("Failed to connect to database at {url}")]
    ConnectionFailed { url: String, #[source] source: std::io::Error },
    
    #[error("Query timeout after {0} seconds")]
    Timeout(u64),
    
    #[error("Internal database error")]
    Internal(#[from] sqlx::Error),
}
```

## 4. Rich Contextual Wrapping

- **DO** use `.context()` or `.with_context()` from anyhow to add high-level meaning to low-level failures. For example, prefer "Failed to fetch user profile: Connection refused" over just "Connection refused".

- **DO** include dynamic metadata in contexts (e.g., IDs, file paths) to make logs actionable.

- **DO** use lazy evaluation with `.with_context(|| format!(...))` to avoid unnecessary string allocations on the success path.

```rust
use anyhow::{Context, Result};
use std::fs;

fn read_config(path: &str) -> Result<String> {
    fs::read_to_string(path)
        // Lazy evaluation avoids allocating the format string if read succeeds
        .with_context(|| format!("Failed to read application config from {}", path))
}
```

## 5. Panic vs. Recoverable Errors

- **NEVER** use `panic!`, `unwrap()`, or `expect()` in library code unless an internal invariant is broken (e.g., "this list cannot be empty here").

- **DO** use `expect("description of why this is safe")` instead of `unwrap()` to document safety assumptions.

- **DO** use `abort` or `panic` only for truly unrecoverable states like memory corruption or failed synchronization primitives.

- **DO** use `#[track_caller]` on functions that might panic (or return custom errors) to ensure the panic location points to the caller, not the utility function.

- **DO** use `compile_error!` for errors that can be detected at compile time, such as invalid feature combinations.

## 6. The "Functional" Error Pipeline

- **DO** leverage combinators like `.map_err()`, `.and_then()`, and `.transpose()` to keep error logic concise and readable.

- **DO** use the `?` operator for clean propagation, but be mindful of the "Error Impedance Match"—ensure the error being propagated is compatible with the function's return type.

- **DO** use `.ok()` to convert a `Result` to an `Option` only when you are explicitly deciding to ignore the specific error detail.

```rust
fn process_input(input: &str) -> Result<u32, ParseError> {
    input
        .trim()
        .parse::<u32>()
        .map_err(|e| ParseError::InvalidNumber(e)) // Convert error type
        .and_then(|num| {
            if num > 100 { Err(ParseError::TooLarge) } else { Ok(num) }
        })
}
```

## 7. Handling Iterators of Results

- **DO** use `collect::<Result<Vec<_>,_>>()` to transform an `Iterator<Item = Result<T, E>>` into a `Result<Vec<T>, E>`. This halts execution on the first error encountered.

- **DO** use `filter_map` or crates like `itertools` if you need to gather all successful results while ignoring or logging failures, rather than failing the whole iteration.

```rust
// Fails completely if any parse fails
let numbers: Result<Vec<u32>, _> = vec!["1", "2", "invalid", "4"]
    .into_iter()
    .map(|s| s.parse::<u32>())
    .collect(); 
```

## 8. Diagnostic Reporting & Backtraces

- **DO** enable backtraces in development via `RUST_BACKTRACE=1`.

- **DO** use crates like `miette` for user-facing CLI tools to provide beautiful, snippet-based error reports.

- **DO** ensure that your root error type supports `source()` for walking the error chain.

- **DO** implement `std::error::Error` for custom types to remain compatible with the broader ecosystem's reporting tools.

## 9. Errors in Concurrency and Async

- **ALWAYS** be careful with errors across async boundaries in `tokio::spawn`. Since spawned tasks run independently, errors must be sent back to the main thread via channels or explicitly logged.

- **DO** use `JoinHandle` to await the result of a spawned task and handle the nested `Result<Result<T, E>, JoinError>`.

- **DO** prefer `tokio::try_join!` or `futures::future::try_join_all` when you need multiple async operations to succeed or fail as a unit.

- **DO** handle poisoned mutexes (`lock().unwrap_or_else(|e| e.into_inner())`) explicitly rather than panicking, unless data corruption makes continuation impossible.

## 10. Errors at System and FFI Boundaries

- **NEVER** let a Rust `Result` or `Panic` cross an FFI boundary. Use return codes and `catch_unwind` to translate Rust errors into a format the host language understands (e.g., int or struct).

- **ALWAYS** map internal domain errors to standardized error codes (e.g., HTTP 404, gRPC NOT_FOUND) in a dedicated translation layer when building APIs and crossing protocol boundaries.

## 11. Performance Considerations

- **DO** use `Box<dyn Error>` or `anyhow::Error` to keep the size of `Result` small if the error type is large (e.g., an enum with many variants). This prevents the "heavy Result" problem that can slow down the "happy path."

- **DO** use `enum_dispatch` or similar patterns if you have many small error types and want to avoid boxing while maintaining a unified interface.

## 12. Error Handling in Traits

- **DO** define an Error associated type in traits that involve fallible operations.

- **DO** consider using type `Error: std::error::Error + Send + Sync + 'static` as a trait bound to ensure errors can be safely moved across threads and reported.

- **DO** use `Infallible` from `std::convert` as the associated `Error` type for trait implementations that cannot fail.

## 13. Testing and Observability

- **DO** write tests using `#[should_panic]` only for invariant checks.

- **DO** verify `Result::Err` variants in unit tests using `matches!` or the `assert_matches` crate to ensure the correct error is returned.

- **DO** integrate errors with the `tracing` crate. Use `tracing::error!(error = %e, "message")` to record structured error data for production monitoring.

- **DO** use "Fault Injection" (mocking network failures or disk full errors) to test the resilience of your error handling logic.