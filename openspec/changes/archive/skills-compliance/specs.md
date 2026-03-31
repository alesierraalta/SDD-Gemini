# Spec: Skills Compliance Fixes

## Requirements
- **R1 (Clippy)**: The codebase must pass `cargo clippy -- -D warnings` without any warnings. Specifically, the `SddPhase::from_key` function in `src/phases.rs` must be removed or utilized.
- **R2 (Testing)**: The execution of `cargo test` must succeed with 0 failing assertions or panics. Specifically, `src/ui.rs:1148` must be aligned with the expected default configuration.
- **R3 (Documentation)**: Standard Rust documentation comments (`///`) must be added to all public structures, enums, and utility functions in `src/ui.rs`, `src/config.rs`, `src/opencode.rs`, `src/phases.rs`, and `src/main.rs`.
- **R4 (Error Handling)**: Hard `.unwrap()` usages causing panics in expected flows must be replaced by returning `Result<T, Box<dyn std::error::Error>>` (or another appropriate error type) using the `?` operator.

## Scenarios

### Scenario 1: Clippy Run
- **Given** the current state of the source code
- **When** the developer runs `cargo clippy -- -D warnings`
- **Then** the terminal outputs no warnings and exits with status 0.

### Scenario 2: Test Suite Run
- **Given** the current state of the test suite
- **When** the developer runs `cargo test`
- **Then** all 14 tests (including `build_sdd_apply_summary_returns_subagent_style_lines`) pass.

### Scenario 3: Error Bubbling in IO
- **Given** paths to non-existent skills directories in `opencode.rs`
- **When** the program attempts to read them
- **Then** it cleanly returns a formatted Error rather than a thread panic.
