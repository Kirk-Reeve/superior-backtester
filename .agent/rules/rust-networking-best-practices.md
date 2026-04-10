---
trigger: glob
globs: *.rs
---

# Rust Networking Best Practices

This document outlines highly detailed, advanced networking best practices for building high-performance, secure, and resilient network applications in Rust.

## 1. Asynchronous I/O and Runtime Architecture

- **DO** choose the right runtime architecture for your workload. While `tokio` (a multi-threaded, work-stealing runtime) is the standard for general-purpose networking, consider thread-per-core runtimes like `glommio` or `monoio` for extreme high-throughput, low-latency systems that bypass cross-thread synchronization overhead.

- **DO** leverage `io_uring` on modern Linux deployments. Utilize crates like `tokio-uring` to achieve true zero-copy, asynchronous I/O at the kernel level, drastically reducing syscall overhead.

- **NEVER** block the async runtime. Never perform heavy CPU-bound tasks or blocking I/O (like `std::fs` or `std::net`) inside async contexts. Offload them using `tokio::task::spawn_blocking` or run them on a dedicated Rayon thread pool.

- **DO** use the `bytes` crate (`Bytes`, `BytesMut`) for network buffers. It provides zero-allocation byte manipulation and cheap cloning via atomic reference counting, which is essential when distributing payloads across multiple async tasks.

- **ALWAYS** explicitly configure your runtime worker threads (e.g., `worker_threads` in `tokio::main`). In containerized environments like Kubernetes, the default `num_cpus` might report the host node's capacity rather than the container's limits, leading to heavy context switching.

## 2. Cryptography and TLS

- **DO** prefer `rustls` over `openssl` bindings (native-tls) whenever possible. `rustls` is written in pure Rust, eliminating entire classes of memory safety vulnerabilities associated with C-based TLS libraries, and often outperforms them in modern deployments.

- **ALWAYS** strictly configure ALPN (Application-Layer Protocol Negotiation) and enforce TLS 1.3. Disable older cipher suites and fallback mechanisms unless strictly required for legacy interoperability.

- **NEVER** bypass certificate checks (e.g., `accept_invalid_certs`) in any production environment. Always handle certificate validation failures gracefully and securely using `webpki`.

## 3. High-Performance Data Serialization

- **DO** utilize zero-copy deserialization. When using serde, use `'a str` and `'a [u8]` with the `#[serde(borrow)]` attribute to read data directly from the network buffer without allocating new Strings or Vecs.

- **DO** evaluate zero-copy serialization frameworks like rkyv or capnproto for internal microservice communication or IPC. These allow you to access structured data directly from mapped memory or network buffers without any deserialization step at all.

- **ALWAYS** enforce strict size limits on incoming payloads before deserialization. Deserializing unbounded streams into memory is a primary vector for Out-Of-Memory (OOM) DoS attacks.

## 4. Protocol Implementation and Parsing

- **ALWAYS** handle partial reads correctly. TCP is a stream-oriented protocol, not a message-oriented one. Use `tokio_util::codec` and the `Decoder/Encoder` traits to cleanly frame byte streams into distinct logical messages.

- **DO** use robust parser combinators like nom or chumsky when implementing custom binary protocols instead of writing manual, error-prone byte-shifting logic.

- **DO** leverage Rust's type system (the Type-State Pattern) to model protocol state machines. Represent states (e.g., Handshake, Authenticated, Streaming) as distinct types to make invalid state transitions unrepresentable and cause compile-time errors rather than runtime bugs.

## 5. Resilience and Middleware (The Tower Ecosystem)

- **DO** abstract network services using the `tower::Service` trait. This allows you to compose modular middleware layers (retries, timeouts, rate limiting) transparently around any network request.

- **ALWAYS** implement load shedding. Use `tower::limit::ConcurrencyLimit` and `tower::load_shed` to reject requests gracefully with a 503 Service Unavailable when the system is at capacity, protecting the service from cascading failures.

- **DO** use advanced retry policies with jitter. Rely on crates like `tower-retry` to implement exponential backoff with randomized jitter to prevent thundering herd problems when upstream services recover.

## 6. Low-Level Socket and Connection Management

- **DO** disable Nagle's algorithm by setting `TCP_NODELAY` to true on your sockets if you are building RPC systems, games, or interactive applications where low latency is strictly more important than network bandwidth efficiency.

- **ALWAYS** tune socket options using the `socket2` crate before binding. Enable `SO_REUSEADDR` and `SO_REUSEPORT` for seamless zero-downtime deployments and better load distribution across multiple acceptor threads.

- **DO** configure TCP keepalives dynamically. Relying on default OS keepalives can leave dead connections lingering for hours. Use the `socket2` or `tcp-keepalive` crates to set aggressive, application-appropriate keepalive intervals.

- **ALWAYS** use robust connection pooling. For databases or custom protocols, use `deadpool` or `bb8`. For HTTP clients, explicitly configure `reqwest` or `hyper` connection pool capacities and idle timeouts to prevent socket exhaustion (`TIME_WAIT` buildup).

## 7. Denial of Service (DoS) Mitigation

- **ALWAYS** implement read and write timeouts on individual connections. Specifically, enforce a minimum data transfer rate (e.g., via a custom tower layer) to protect against Slowloris attacks where a malicious client sends data one byte at a time.

- **ALWAYS** enforce strict global and per-IP connection limits. Use asynchronous semaphores (`tokio::sync::Semaphore`) to cap the maximum number of concurrent file descriptors your application consumes to prevent the OS from killing your process.

## 8. Memory Management and Buffer Tuning

- **DO** pre-allocate buffers when expected message sizes are known or bounded. This minimizes reliance on the global allocator during high-throughput phases, reducing lock contention.

- **DO** use memory pools (like `sharded-slab`) for frequently allocated, short-lived network contexts or connection states if profiling shows allocator pressure.

## 9. Observability: Tracing and Metrics

- **ALWAYS** use the tracing ecosystem instead of standard logging (log). Network events are asynchronous and concurrent; tracing provides structured, span-based telemetry that preserves the causal context across thread boundaries and `.await` points.

- **DO** implement distributed tracing. Use tracing-opentelemetry to inject and extract W3C Trace Context headers in your network boundaries, allowing you to trace a single request's lifecycle across multiple distinct Rust microservices.

- **DO** track active connection counts and task metrics. Instrument your Tokio runtime (e.g., via `tokio-metrics`) to monitor task queue delays, schedule latency, and resource starvation.

## 10. DNS and Resolution

- **DO** use a pure-Rust, async DNS resolver like `hickory-dns` (formerly `trust-dns`). The standard library's `ToSocketAddrs` blocks the thread and relies on the OS `getaddrinfo`, which can stall your async runtime during slow DNS lookups.

- **DO** implement DNS caching within your application if you are making high-frequency requests to a dynamically resolved endpoint, honoring the TTL provided by the DNS records.

## 11. Backpressure and Stream Management

- **ALWAYS** respect backpressure. When working with TCP streams or protocols like HTTP/2 and gRPC, ensure your application logic does not outpace the network's ability to transmit data. If a socket buffer fills up, `.await` on the write operation rather than buffering endlessly in userspace.

- **NEVER** use unbounded channels (e.g., `unbounded_channel`) for network event routing, as consumer stalls will inevitably lead to memory exhaustion. Always bound all asynchronous channels (e.g., `tokio::sync::mpsc::channel`).

## 12. Testing and Mocking Network Services

- **DO** inject abstract I/O traits (like `AsyncRead` and `AsyncWrite`) instead of concrete `TcpStream` types into your handlers. This allows you to inject in-memory buffers (`std::io::Cursor` or `tokio-test::io::Builder`) for fast, deterministic unit testing.

- **DO** use `tokio::time::pause()` in tests. This allows you to deterministically test retry logic, exponential backoff, and timeouts instantly without waiting for actual wall-clock time to pass.

- **DO** use property-based testing (`proptest`) or fuzzing (`cargo-fuzz`) on your protocol parsers to ensure they cannot panic or enter infinite loops when fed malformed or malicious byte streams.