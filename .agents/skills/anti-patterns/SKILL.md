---
name: anti-patterns
description: Common pitfalls and what to avoid in Rust.
---

## Purpose
Avoid common mistakes that lead to poor performance or complexity.

## Rules

### [anti-unnecessary-borrow](rules/anti-unnecessary-borrow.md)
Avoid redundant double-borrows (`&&T`).

### [anti-needless-collect](rules/anti-needless-collect.md)
Do not `collect()` an iterator if only its count is needed.

### [anti-redundant-clone](rules/anti-redundant-clone.md)
Remove calls to `.clone()` where ownership already exists.

### [anti-box-small-types](rules/anti-box-small-types.md)
Do not heap-allocate small, stack-allocated primitives.

### [anti-dynamic-dispatch-hot](rules/anti-dynamic-dispatch-hot.md)
Avoid `dyn Trait` in extremely tight, performance-critical loops.

### [anti-excessive-wrapping](rules/anti-excessive-wrapping.md)
Prevent over-layering types (e.g., `Option<Result<Option<T>, E>>`).

### [anti-unsafe-overload](rules/anti-unsafe-overload.md)
Do not use `unsafe` to bypass local compiler checks lazy coding.

### [anti-global-mutable](rules/anti-global-mutable.md)
Avoid global mutable state (`static mut`).

### [anti-manual-memcpy](rules/anti-manual-memcpy.md)
Favor `copy_from_slice` over manual loop copying.

### [anti-panic-lib](rules/anti-panic-lib.md)
Never use `panic!`, `unwrap!`, or `expect!` in library code.

### [anti-large-stack-const](rules/anti-large-stack-const.md)
Avoid massive constants on the stack; use `Box` or `include_bytes!`.

### [anti-clunky-error-matching](rules/anti-clunky-error-matching.md)
Use nested matching or `anyhow::ensure!` for cleaner errors.

### [anti-over-abstraction](rules/anti-over-abstraction.md)
Avoid designing complex trait hierarchies before they are needed.

### [anti-unidiomatic-casting](rules/anti-unidiomatic-casting.md)
Use `TryFrom`/`TryInto` instead of `as` for lossy conversions.

### [anti-non-idiomatic-termination](rules/anti-non-idiomatic-termination.md)
Return `Result<(), E>` from `main` instead of calling `process::exit`.
