---
name: async-await
description: Async/Await best practices and concurrency patterns.
---

## Purpose
Ensure safe and high-performance asynchronous operations using Tokio.

## Rules

### [async-tokio-runtime](rules/async-tokio-runtime.md)
Use the Tokio runtime for production-grade async applications.

### [async-no-lock-await](rules/async-no-lock-await.md)
Do not hold non-async locks (like `std::sync::Mutex`) across an `.await`.

### [async-spawn-blocking](rules/async-spawn-blocking.md)
Offload compute-heavy work to `spawn_blocking`.

### [async-tokio-fs](rules/async-tokio-fs.md)
Prefer `tokio::fs` over `std::fs` inside async functions.

### [async-cancellation-token](rules/async-cancellation-token.md)
Use `CancellationToken` for coordinated graceful shutdown.

### [async-join-parallel](rules/async-join-parallel.md)
Use `tokio::join!` for concurrency of multiple tasks.

### [async-try-join](rules/async-try-join.md)
Iterate on fallible tasks concurrently using `tokio::try_join!`.

### [async-select-racing](rules/async-select-racing.md)
Manage racing operations or timeouts using `tokio::select!`.

### [async-bounded-channel](rules/async-bounded-channel.md)
Favor bounded channels to manage backpressure.

### [async-mpsc-queue](rules/async-mpsc-queue.md)
Use `mpsc` for standard async producer-consumer patterns.

### [async-broadcast-pubsub](rules/async-broadcast-pubsub.md)
Use `broadcast` for one-to-many event notification.

### [async-watch-latest](rules/async-watch-latest.md)
Use `watch` to share a frequently changing value.

### [async-oneshot-response](rules/async-oneshot-response.md)
Facilitate request-response pairs using `oneshot`.

### [async-joinset-structured](rules/async-joinset-structured.md)
Manage dynamic groups of tasks with `JoinSet`.

### [async-clone-before-await](rules/async-clone-before-await.md)
Clone data and release locks *before* hitting an `.await`.
