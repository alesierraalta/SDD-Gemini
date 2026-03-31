---
name: error-handling
description: Error handling best practices for Rust.
---

## Purpose
Ensure robust and idiomatic error propagation and reporting.

## Rules

### [err-thiserror-lib](rules/err-thiserror-lib.md)
Use `thiserror` for library error types.

### [err-anyhow-app](rules/err-anyhow-app.md)
Use `anyhow` for application error handling.

### [err-result-over-panic](rules/err-result-over-panic.md)
Return `Result`, don't panic on expected errors.

### [err-context-chain](rules/err-context-chain.md)
Add context with `.context()` or `.with_context()`.

### [err-no-unwrap-prod](rules/err-no-unwrap-prod.md)
Never use `.unwrap()` in production code.

### [err-expect-bugs-only](rules/err-expect-bugs-only.md)
Use `.expect()` only for programming errors.

### [err-question-mark](rules/err-question-mark.md)
Use `?` operator for clean propagation.

### [err-from-impl](rules/err-from-impl.md)
Use `#[from]` for automatic error conversion.

### [err-source-chain](rules/err-source-chain.md)
Use `#[source]` to chain underlying errors.

### [err-lowercase-msg](rules/err-lowercase-msg.md)
Error messages: lowercase, no trailing punctuation.

### [err-doc-errors](rules/err-doc-errors.md)
Document errors with `# Errors` section.

### [err-custom-type](rules/err-custom-type.md)
Create custom error types instead of `Box<dyn Error>`.
