---
name: performance-patterns
description: High-level patterns for fast Rust code.
---

## Purpose
Apply battle-tested patterns for optimal performance.

## Rules

### [perf-iter-over-index](rules/perf-iter-over-index.md)
Use iterators instead of manual index loops where possible.

### [perf-iter-lazy](rules/perf-iter-lazy.md)
Keep iterator chains lazy until the final consumption.

### [perf-collect-once](rules/perf-collect-once.md)
Avoid multiple intermediate `collect()` calls.

### [perf-entry-api](rules/perf-entry-api.md)
Efficiently modify map entries using the `entry()` API.

### [perf-drain-reuse](rules/perf-drain-reuse.md)
Use `drain()` to process and clear collections while keeping the buffer.

### [perf-extend-batch](rules/perf-extend-batch.md)
Insert multiple items efficiently using `extend()`.

### [perf-chain-avoid](rules/perf-chain-avoid.md)
Be cautious with `chain()` in performance-critical loops.

### [perf-collect-into](rules/perf-collect-into.md)
Reuse buffers by collecting into a pre-allocated container.

### [perf-black-box-bench](rules/perf-black-box-bench.md)
Prevent compiler elision in benchmarks via `black_box()`.

### [perf-release-profile](rules/perf-release-profile.md)
Customize the release profile (LTO, panic strategy, etc.).

### [perf-profile-first](rules/perf-profile-first.md)
Always verify bottlenecks with a profiler before optimizing.
