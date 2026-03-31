---
name: type-safety
description: Design for compile-time safety and domain modeling.
---

## Purpose
Leverage Rust's type system to eliminate runtime errors.

## Rules

### [type-newtype-ids](rules/type-newtype-ids.md)
Prevent ID confusion by wrapping them in newtypes.

### [type-newtype-validated](rules/type-newtype-validated.md)
Represent validated concepts (Email, SSN) as newtypes.

### [type-enum-states](rules/type-enum-states.md)
Replace multiple booleans with a state machine enum.

### [type-option-nullable](rules/type-option-nullable.md)
Use `Option<T>` for any value that might be absent.

### [type-result-fallible](rules/type-result-fallible.md)
Return `Result<T, E>` for any function that can fail.

### [type-phantom-marker](rules/type-phantom-marker.md)
Utilize `PhantomData<T>` to encode extra type-level information.

### [type-never-diverge](rules/type-never-diverge.md)
Use the `!` (never) type for functions that do not return.

### [type-generic-bounds](rules/type-generic-bounds.md)
Apply generic bounds sparingly and only where needed.

### [type-no-stringly](rules/type-no-stringly.md)
Avoid "stringly-typed" APIs; use enums or specific types.

### [type-repr-transparent](rules/type-repr-transparent.md)
Apply `#[repr(transparent)]` to FFI-critical newtypes.
