---
name: clippy-linting
description: Configuring and using Clippy for code health.
---

## Purpose
Use automated analysis to catch common bugs and style issues.

## Rules

### [lint-deny-correctness](rules/lint-deny-correctness.md)
Always `#![deny(clippy::correctness)]` to catch logic bugs.

### [lint-warn-suspicious](rules/lint-warn-suspicious.md)
Heed warnings from `clippy::suspicious`.

### [lint-warn-style](rules/lint-warn-style.md)
Follow idiomatic Rust style from `clippy::style`.

### [lint-warn-complexity](rules/lint-warn-complexity.md)
Keep code readable by listening to `clippy::complexity`.

### [lint-warn-perf](rules/lint-warn-perf.md)
Optimize your code via `clippy::perf` hints.

### [lint-pedantic-selective](rules/lint-pedantic-selective.md)
Apply `clippy::pedantic` lints on a case-by-case basis.

### [lint-missing-docs](rules/lint-missing-docs.md)
Ensure public items are documented using `#![warn(missing_docs)]`.

### [lint-unsafe-doc](rules/lint-unsafe-doc.md)
Require safe-documentation for all unsafe blocks.

### [lint-cargo-metadata](rules/lint-cargo-metadata.md)
Run Clippy over your package metadata.

### [lint-rustfmt-check](rules/lint-rustfmt-check.md)
Enforce formatting consistency in CI via `rustfmt --check`.

### [lint-workspace-lints](rules/lint-workspace-lints.md)
Define shared lint configurations at the workspace level.
