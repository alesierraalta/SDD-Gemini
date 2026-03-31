---
name: testing
description: comprehensive testing strategies for Rust.
---

## Purpose
Build confidence through unit, integration, and property testing.

## Rules

### [test-cfg-test-module](rules/test-cfg-test-module.md)
Wrap internal unit tests in `#[cfg(test)] mod tests`.

### [test-use-super](rules/test-use-super.md)
Import current module contents into tests via `use super::*;`.

### [test-integration-dir](rules/test-integration-dir.md)
Place external tests in a dedicated `tests/` directory.

### [test-descriptive-names](rules/test-descriptive-names.md)
Use long, descriptive names for test functions.

### [test-arrange-act-assert](rules/test-arrange-act-assert.md)
Structurally separate setup, execution, and verification.

### [test-proptest-properties](rules/test-proptest-properties.md)
Use `proptest` for property-based data generation and testing.

### [test-mockall-mocking](rules/test-mockall-mocking.md)
Utilize `mockall` for mocking trait implementations.

### [test-mock-traits](rules/test-mock-traits.md)
Design dependencies as traits to facilitate simulation in tests.

### [test-fixture-raii](rules/test-fixture-raii.md)
Manage test teardown using the active RAII (Drop) pattern.

### [test-tokio-async](rules/test-tokio-async.md)
Test async logic using the `#[tokio::test]` macro.

### [test-should-panic](rules/test-should-panic.md)
Assert expected failures using `#[should_panic]`.

### [test-criterion-bench](rules/test-criterion-bench.md)
Use `criterion` for accurate micro-benchmarking.

### [test-doctest-examples](rules/test-doctest-examples.md)
Ensure code examples in docs remain valid via `cargo test`.
