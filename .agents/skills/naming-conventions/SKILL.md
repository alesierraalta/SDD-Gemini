---
name: naming-conventions
description: Standard Rust naming and style guidelines.
---

## Purpose
Maintain consistent and idiomatic Rust code style.

## Rules

### [name-types-camel](rules/name-types-camel.md)
Use `UpperCamelCase` for all type names (structs, enums, traits).

### [name-variants-camel](rules/name-variants-camel.md)
Use `UpperCamelCase` for enum variants.

### [name-funcs-snake](rules/name-funcs-snake.md)
Apply `snake_case` to functions, methods, and modules.

### [name-consts-screaming](rules/name-consts-screaming.md)
Name constants and statics using `SCREAMING_SNAKE_CASE`.

### [name-lifetime-short](rules/name-lifetime-short.md)
Keep lifetimes short and lowercase (`'a`, `'de`).

### [name-type-param-single](rules/name-type-param-single.md)
Use single uppercase letters for generic parameters (`T`, `U`).

### [name-as-free](rules/name-as-free.md)
Prefix fast reference conversions with `as_`.

### [name-to-expensive](rules/name-to-expensive.md)
Prefix resource-heavy conversions with `to_`.

### [name-into-ownership](rules/name-into-ownership.md)
Prefix operations that consume `self` with `into_`.

### [name-no-get-prefix](rules/name-no-get-prefix.md)
Do not use `get_` for simple attribute getters.

### [name-is-has-bool](rules/name-is-has-bool.md)
Use `is_`, `has_`, or `can_` for boolean checks.

### [name-iter-convention](rules/name-iter-convention.md)
Follow the `iter`, `iter_mut`, and `into_iter` naming pattern.

### [name-iter-method](rules/name-iter-method.md)
Maintain consistency in iterator-returning method names.

### [name-iter-type-match](rules/name-iter-type-match.md)
Ensure the name of the iterator type matches the method.

### [name-acronym-word](rules/name-acronym-word.md)
Treat acronyms as words (e.g., `Uuid`, `Http`).

### [name-crate-no-rs](rules/name-crate-no-rs.md)
Avoid adding the `-rs` suffix to crate names.
