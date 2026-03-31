---
name: api-design
description: idiomatic Rust API design principles.
---

## Purpose
Create APIs that are discoverable, safe, and flexible.

## Rules

### [api-builder-pattern](rules/api-builder-pattern.md)
Use the Builder pattern to construct complex objects.

### [api-builder-must-use](rules/api-builder-must-use.md)
Apply `#[must_use]` to builder patterns to prevent forgotten terminal calls.

### [api-newtype-safety](rules/api-newtype-safety.md)
Use newtypes to enforce type-level distinctions.

### [api-typestate](rules/api-typestate.md)
Model state transitions using the Typestate pattern.

### [api-sealed-trait](rules/api-sealed-trait.md)
Seal traits to restrict implementation to your own crate.

### [api-extension-trait](rules/api-extension-trait.md)
Add methods to foreign types using extension traits.

### [api-parse-dont-validate](rules/api-parse-dont-validate.md)
Parse unstructured data into validated types at boundary points.

### [api-impl-into](rules/api-impl-into.md)
Accept `impl Into<T>` to make your function more ergonomic.

### [api-impl-asref](rules/api-impl-asref.md)
Accept `impl AsRef<T>` for generic borrowed-data access.

### [api-must-use](rules/api-must-use.md)
Explicitly mark result-returning functions as `#[must_use]`.

### [api-non-exhaustive](rules/api-non-exhaustive.md)
Protect your enums and structs with `#[non_exhaustive]`.

### [api-from-not-into](rules/api-from-not-into.md)
Implement `From` instead of `Into` (the latter is auto-implemented).

### [api-default-impl](rules/api-default-impl.md)
Provide an implementation of `Default` where appropriate.

### [api-common-traits](rules/api-common-traits.md)
Eagerly implement `Debug`, `Clone`, and `PartialEq`.

### [api-serde-optional](rules/api-serde-optional.md)
Make serialization features optional behind feature flags.
