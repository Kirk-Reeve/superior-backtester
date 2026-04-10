---
trigger: glob
globs: *.rs
---

# Rust Coding Best Practices

This document outlines the coding standards and best practices to be followed by all Antigravity agents working on Rust projects. Adherence to these rules ensures code quality, maintainability, and security.

## 1. Code Formatting

All Rust code **must** be formatted with the standard Rust toolchain formatter, `rustfmt`. This ensures a consistent code style across the entire project.

**Action:** Before committing any code, run the following command:

```sh
cargo fmt
```

## 2. Code Linting

All code **must** be free of warnings from `clippy`, the Rust linter. This helps to catch common mistakes, performance issues, and non-idiomatic code. All clippy warnings should be treated as errors.

**Action:** Run the following command and fix all reported issues:

```sh
cargo clippy -- -D warnings
```

## 3. Testing

All new features, changes, and bug fixes **must** be accompanied by relevant unit, integration, or functional tests. The entire test suite must pass before any code is merged.

**Action:** Run the full test suite with this command:

```sh
cargo test
```

## 4. Documentation

All public-facing items (functions, structs, enums, traits, and modules) **must** have clear and concise documentation comments. This is crucial for maintainability and collaboration.

**Action:** To check documentation coverage and build the project docs, run:

```sh
cargo doc --no-deps
```

## 5. Dependency Security and Maintenance

Dependencies **must** be regularly checked for known security vulnerabilities and kept up to date.

**Action:** Run the following commands to audit dependencies:

1. **Check for outdated dependencies:** `cargo outdated`
2. **Audit for security vulnerabilities:** `cargo audit`

*Note: You may need to install these tools via `cargo install cargo-update` and `cargo install cargo-audit` if they are not already installed.*

## 6. Error Handling

Robust error handling is critical for reliable software. In Rust, this is primarily achieved through the `Result` and `Option` enums.

- **NEVER** use `.unwrap()` or `.expect()` on `Result` or `Option` types in production code. These calls will panic and crash the application if the value is `Err` or `None`. They are only acceptable in tests or in situations where a panic is the desired behavior and has been explicitly justified (e.g., during application startup for unrecoverable configuration errors).
- **DO** use pattern matching (`match`), `if let`, and `while let` to handle `Result` and `Option` types gracefully.
- **DO** use combinators like `map`, `and_then`, `or_else`, and `unwrap_or_default` to write more concise and readable error handling code.
- **DO** implement the `std::error::Error` trait for custom error types to provide rich, interoperable error information.

## 7. Concurrency

Rust's ownership model provides strong compile-time guarantees for memory and thread safety. Leverage these features to write safe and efficient concurrent code.

- **DO** prefer using message passing with channels (`std::sync::mpsc`) for communication between threads over sharing memory. "Do not communicate by sharing memory; instead, share memory by communicating."
- When shared state is necessary, **DO** use thread-safe smart pointers like `Arc` (Atomic Reference Counting) and synchronization primitives like `Mutex` or `RwLock`.
- **BEWARE** of deadlocks when using locks. Always acquire locks in a consistent order and hold them for the shortest possible duration.
- **AVOID** `unsafe` code for concurrency unless absolutely necessary and thoroughly reviewed.

## 8. Module and Crate Organization

A well-organized codebase is easier to understand, maintain, and test.

- **DO** group related functionality into modules. Use `mod.rs` for parent modules or a file with the same name as the module for submodules.
- **DO** keep modules small and focused on a single responsibility.
- **DO** use a library crate (`lib.rs`) for the core logic of your application and a binary crate (`main.rs`) for the executable entry point. This promotes code reuse and testability.
- **DO** make APIs clear and explicit. Use the `pub` keyword to expose only what is necessary for other parts of the codebase.

## 9. Unsafe Code

The `unsafe` keyword provides a way to bypass some of Rust's compile-time safety checks. It should be used sparingly and with extreme caution.

- **AVOID** `unsafe` code whenever possible. Always look for a safe alternative first.
- If `unsafe` is necessary, **DO** minimize its scope. Encapsulate it within a small, well-defined function or module.
- **DO** provide extensive documentation and comments for any `unsafe` block, explaining exactly why it is necessary and what invariants must be upheld by the caller to ensure safety. The comment should justify the use of `unsafe` and explain how the code remains sound.
- Every `unsafe` block **must** be accompanied by a `// SAFETY:` comment explaining why the code is safe.

## 10. Performance

Rust provides the tools for writing highly performant code, but it's important to use them correctly.

- **DO** choose the right data structures for the job. Understand the performance characteristics of `Vec`, `HashMap`, `BTreeMap`, etc.
- **DO** be mindful of allocations. Avoid unnecessary cloning by using references and borrowing where possible. Use tools like a profiler to identify and optimize hot paths.
- **DO** use iterators and their adapters (`map`, `filter`, `fold`, etc.). They are often more efficient than manual loops and can be more expressive.
- **DO** leverage zero-cost abstractions. Rust's traits and generics allow for high-level abstractions without runtime overhead.
