---
name: memory-optimization
description: Memory optimization and allocation best practices.
---

## Purpose
Minimize allocations and optimize memory usage patterns.

## Rules

### [mem-with-capacity](rules/mem-with-capacity.md)
Use `with_capacity()` when the final size is known.

### [mem-smallvec](rules/mem-smallvec.md)
Use `SmallVec` for collections that are usually small.

### [mem-arrayvec](rules/mem-arrayvec.md)
Use `ArrayVec` for groups of fixed-size items.

### [mem-box-large-variant](rules/mem-box-large-variant.md)
Box large enum variants to reduce the overall enum size.

### [mem-boxed-slice](rules/mem-boxed-slice.md)
Use `Box<[T]>` instead of `Vec<T>` for fixed-size collections.

### [mem-thinvec](rules/mem-thinvec.md)
Use `ThinVec` for often-empty vectors.

### [mem-clone-from](rules/mem-clone-from.md)
Use `clone_from()` to reuse previous allocations.

### [mem-reuse-collections](rules/mem-reuse-collections.md)
Reuse collection buffers by calling `clear()` in loops.

### [mem-avoid-format](rules/mem-avoid-format.md)
Avoid `format!()` when string literals or simpler methods suffice.

### [mem-write-over-format](rules/mem-write-over-format.md)
Use `write!()` into a buffer instead of `format!()`.

### [mem-arena-allocator](rules/mem-arena-allocator.md)
Use an arena for batch-allocated objects with a shared lifetime.

### [mem-zero-copy](rules/mem-zero-copy.md)
Use zero-copy patterns with slices and byte buffers.

### [mem-compact-string](rules/mem-compact-string.md)
Use `CompactString` for small-string optimization.

### [mem-smaller-integers](rules/mem-smaller-integers.md)
Use the smallest integer type that accurately represents the data.

### [mem-assert-type-size](rules/mem-assert-type-size.md)
Use static assertions to protect the size of critical types.
