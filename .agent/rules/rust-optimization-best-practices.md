---
trigger: glob
globs: *.rs
---

# Rust Optimization Best Practices

This document outlines the optimization best practices required for development in Rust.

## 1. Profiling & Telemetry

- **ALWAYS** profile using hardware performance counters (e.g., `perf`, `vtune`) rather than relying on source-level instrumentation alone.

- **DO** use flamegraphs and cache-miss analysis (like cachegrind) to identify L1/L2 cache evictions in the main execution loops.

- **NEVER** leave `println!`, `dbg!`, or synchronous logging macros in hot loops; I/O blocking will significantly degrade performance.

- **DO NOT** guess performance bottlenecks; modern system performance is often non-intuitive, so rely strictly on statistical benchmarks via criterion or divan.

- **DO** use asynchronous, zero-allocation telemetry (e.g., tracing with a statically allocated, lock-free ring buffer) to record execution data without pausing the thread.

## 2. Memory Management & Layout

- **ALWAYS** design data structures using Data-Oriented Design (DOD). Use Struct of Arrays (SoA) instead of Array of Structs (AoS) to maximize SIMD vectorization for high-throughput data processing.

- **NEVER** allocate memory dynamically (`Box`, `Vec`, `String`) during the active execution phase. The global allocator should not be invoked once the primary processing loop starts.

- **DO** use stack-allocated arrays, the `heapless` crate, or pre-allocated arenas initialized entirely during the application's initialization sequence.

- **DO NOT** ignore struct padding and alignment.

- **ALWAYS** use `#[repr(C)]` or `#[repr(align(64))]` to align critical data structures to 64-byte CPU cache line boundaries to eliminate false sharing across CPU cores.

## 3. Mathematical Processing & SIMD

- **ALWAYS** leverage `core::arch` for explicit SIMD intrinsics (AVX-512, NEON) when calculating performance-critical mathematical transformations.

- **DO** use explicit `#![no_std]` if running on embedded systems to eliminate OS overhead, stack unwinding code, and standard library bloat.

- **NEVER** use standard floating-point operations where strict determinism across nodes is required; utilize fixed-point arithmetic or strictly deterministic software floats to achieve consensus.

- **DO NOT** use trigonometric functions from standard libraries in the inner loop; use pre-calculated lookup tables (LUTs) or fast-math approximations where absolute IEEE 754 precision is not strictly required.

- **DO** utilize the `wide` or `ultraviolet` crates for zero-cost, explicit SIMD abstractions over data coordinates.

## 4. Concurrency & Real-Time Constraints

- **NEVER** use standard `Mutex` or `RwLock` primitives in high-performance loops; OS-level context switching and priority inversion will cause significant latency.

- **ALWAYS** use lock-free data structures, atomic operations (`core::sync::atomic`) with precise memory orderings (Release/Acquire), or message-passing via bounded lock-free queues.

- **DO** pin critical thread priorities and CPU affinities using OS-level APIs to ensure high-priority controllers are never prematurely preempted by the scheduler.

- **DO NOT** use `.await` or asynchronous runtimes (`tokio`, `async-std`) in hard-real-time control loops; polling overhead and executor scheduling introduce non-deterministic latency spikes.

## 5. Compiler & Linker Configurations

- **ALWAYS** compile the release build with `lto = "fat"`, `codegen-units = 1`, and `panic = "abort"` in your `Cargo.toml` to maximize cross-crate inlining and minimize branching.

- **DO** target the specific microarchitecture of the host system using `RUSTFLAGS="-C target-cpu=native"` (or the exact CPU target) to unlock advanced instruction sets automatically.

- **DO NOT** compile performance-critical binaries without applying Profile-Guided Optimization (PGO); gather execution profiles in a realistic environment, then feed them back into `rustc` for the final build.

- **DO** consider using the `rustflags = ["-C", "opt-level=3", "-C", "target-feature=+crt-static"]` to ensure a statically linked, fully optimized executable.

## 6. Safety Boundaries & Branching

- **NEVER** allow a `panic!` to occur in a production loop. Use statically verified state machines (the Typestate Pattern) to make illegal states unrepresentable at compile time.

- **ALWAYS** use `#[deny(clippy::unwrap_used, clippy::expect_used)]` in your CI pipeline to force explicit error handling or graceful degradation via `Result` and `Option`.

- **DO NOT** rely on the compiler to elide all bounds checks in complex data matrices.

- **DO** use `.get_unchecked()` or `core::hint::unreachable_unchecked()` ONLY when you have absolute proof of invariants, specifically to eliminate branch-prediction misses in the inner loops.

## 7. Memory Aliasing & Mutability

- **ALWAYS** leverage Rust's strict aliasing rules (mutable XOR shared) to allow the compiler's LLVM backend to aggressively optimize and reorder memory accesses.

- **NEVER** use `RefCell` or `Rc` in the hot path; the runtime borrow checking and reference counting mutations will destroy instruction pipelining and predictability.

- **DO NOT** use interior mutability (`UnsafeCell`) unless it is wrapped in a rigorously audited, lock-free concurrency primitive specific to your architecture.

- **DO** pass large, read-only data structures by reference rather than copying them, ensuring the L1 cache is not polluted with redundant data.

## 8. Generic Programming & Monomorphization

- **ALWAYS** use static dispatch (generics with trait bounds) instead of dynamic dispatch (`dyn Trait`) in the primary loops to allow for maximum inlining.

- **DO NOT** over-monomorphize; extreme use of generics across many types can lead to instruction cache (i-cache) bloat and increased binary sizes, causing performance drops.

- **DO** use `#[inline(always)]` sparingly, only for trivial accessor functions or when profiling proves the compiler's heuristics failed on a critical path.

- **NEVER** use `Box<dyn Trait>` for heterogeneous collections of high-frequency emitters; use enums instead to keep memory contiguous and dispatch static.

## 9. Error Handling & Branch Prediction

- **DO** use `Result` heavily, but design the "happy path" to be completely branch-free using arithmetic tricks, bitwise operations, or `core::num` methods where possible.

- **DO NOT** use complex `match` statements in the innermost loop if they compile down to indirect jumps; prefer flat data structures or lookup tables for state resolution.

- **ALWAYS** mark cold paths (like emergency shutdown sequences) using `#[cold]` to instruct the branch predictor to optimize strictly for the nominal execution window.

- **NEVER** use the `?` operator in a way that introduces hidden branching in nanosecond-critical loops without first verifying the generated assembly.

## 10. External FFI (Foreign Function Interface)

- **DO** use `#[repr(transparent)]` when wrapping single-value FFI types to guarantee zero-cost ABI translation.

- **NEVER** cross the FFI boundary inside the inner performance loop; the context switch and LLVM optimization barrier are too costly.

- **ALWAYS** batch FFI calls into larger, contiguous data payloads if interaction with legacy libraries is necessary.

- **DO NOT** forget to use `core::ffi::c_void` and strictly sized integers (`u32`, `i64`) to prevent architecture-dependent layout mismatches between the Rust controller and external hardware.

## 11. Compile-Time Evaluation & Constants

- **ALWAYS** compute static data matrices and constants at compile time using `const fn` to eliminate runtime initialization overhead.

- **NEVER** delay calculations to runtime if all inputs are known during the compilation phase.

- **DO** utilize the `const_assert!` macro (or similar hacks/const panics) to enforce limits at compile time, ensuring the binary cannot boot with invalid configurations.

- **DO NOT** abuse `const fn` for massive arrays that dramatically increase compilation time without providing a measurable runtime benefit in the hot loop.

## 12. Loop Optimization & Iteration

- **ALWAYS** prefer iterator combinators (`map`, `filter`, `fold`) over manual for loops when processing contiguous arrays, as the compiler is significantly better at proving and eliding bounds checks.

- **NEVER** use opaque or deeply nested iterators that defeat the compiler's loop unrolling heuristics in the primary processing engine.

- **DO** manually unroll critical micro-loops if analyzing the assembly proves `rustc` failed to unroll a bounded loop dealing with a fixed number of dimensions.

- **DO NOT** mutate the collection while iterating, as it forces the compiler to insert expensive safety checks and often invalidates SIMD vectorization.

## 13. Hardware Interfacing & Cache Management

- **ALWAYS** use non-temporal stores when writing final telemetry data to memory, bypassing the cache entirely to keep L1/L2 pristine for high-frequency simulations.

- **DO** prefetch memory using `core::intrinsics::prefetch_read_data` for upcoming data nodes before they are needed in the main loop to hide RAM latency.

- **NEVER** interleave DMA (Direct Memory Access) buffers with standard application memory; this causes severe cache invalidation and unpredictable latency spikes.

- **DO NOT** rely on default memory mappers; configure the hardware MMU to mark memory-mapped I/O (MMIO) registers as strictly uncached and volatile to prevent compiler optimizations from erasing hardware reads.

## 14. Power & Thermal Dynamics

- **ALWAYS** implement thermal-aware task scheduling; if the primary calculation cores reach critical temperatures, algorithmically degrade mathematical precision before the hardware forcefully downclocks and breaks real-time deadlines.

- **NEVER** use busy-wait spinlocks (loop `{}`) without `core::hint::spin_loop()`, as this unnecessarily spikes power consumption and thermal load.

- **DO** characterize the power draw of specific SIMD instructions; extreme vectorization can sometimes trigger power-throttling on specific CPU microarchitectures, unintentionally slowing the entire clock domain.

- **DO NOT** allow the processor to enter deep sleep states (C-states) during active execution; the wake-up latency will fatally disrupt performance-critical timing.