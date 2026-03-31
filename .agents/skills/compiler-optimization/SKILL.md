---
name: compiler-optimization
description: Tips for maximizing compiler optimizations.
---

## Purpose
Help the compiler generate the fastest possible machine code.

## Rules

### [opt-inline-small](rules/opt-inline-small.md)
Use `#[inline]` for small, frequently called functions.

### [opt-inline-always-rare](rules/opt-inline-always-rare.md)
Reserve `#[inline(always)]` for critical performance hot-spots only.

### [opt-inline-never-cold](rules/opt-inline-never-cold.md)
Mark cold (infrequent) functions as `#[inline(never)]`.

### [opt-cold-unlikely](rules/opt-cold-unlikely.md)
Hint to the compiler that a path is rare using `#[cold]`.

### [opt-likely-hint](rules/opt-likely-hint.md)
Provide explicit branch weights using `likely()` or `unlikely()`.

### [opt-lto-release](rules/opt-lto-release.md)
Enable Link-Time Optimization (LTO) in release profiles.

### [opt-codegen-units](rules/opt-codegen-units.md)
Set `codegen-units = 1` for maximal binary optimization.

### [opt-pgo-profile](rules/opt-pgo-profile.md)
Deploy Profile-Guided Optimization (PGO) for top performance.

### [opt-target-cpu](rules/opt-target-cpu.md)
Compile for `target-cpu=native` for local performance gains.

### [opt-bounds-check](rules/opt-bounds-check.md)
Stay within standard iterators to eliminate manual bounds checks.

### [opt-simd-portable](rules/opt-simd-portable.md)
Exploit vectorization using the portable SIMD API.

### [opt-cache-friendly](rules/opt-cache-friendly.md)
Structure data (e.g., SoA) for optimal CPU cache utilization.
