---
name: documentation
description: Best practices for writing crate and item documentation.
---

## Purpose
Make code understandable for users and maintainers.

## Rules

### [doc-all-public](rules/doc-all-public.md)
Provide a doc comment (`///`) for every public API item.

### [doc-module-inner](rules/doc-module-inner.md)
Annotate modules with top-level `//!` comments.

### [doc-examples-section](rules/doc-examples-section.md)
Include an `# Examples` header with runnable code snippets.

### [doc-errors-section](rules/doc-errors-section.md)
Explicitly document failure modes under an `# Errors` header.

### [doc-panics-section](rules/doc-panics-section.md)
Warning users about potential panics under a `# Panics` header.

### [doc-safety-section](rules/doc-safety-section.md)
Mandatory `# Safety` documentation for all `unsafe` operations.

### [doc-question-mark](rules/doc-question-mark.md)
Use idiomatic `?` error handling in documentation examples.

### [doc-hidden-setup](rules/doc-hidden-setup.md)
Hide boilerplate setup code from rendered docs using `#`.

### [doc-intra-links](rules/doc-intra-links.md)
Provide clickable links between items using `[ItemName]`.

### [doc-link-types](rules/doc-link-types.md)
Aggressively link to related types to improve navigation.

### [doc-cargo-metadata](rules/doc-cargo-metadata.md)
Populate `Cargo.toml` with author, license, and repository links.
