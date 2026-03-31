---
name: ownership-borrowing
description: Ownership & Borrowing best practices for Rust.
---

## Purpose
Apply these rules to manage memory safely and efficiently via Rust's ownership system.

## Rules

### [own-borrow-over-clone](rules/own-borrow-over-clone.md)
Prefer `&T` borrowing over `.clone()` to avoid unnecessary allocations.

### [own-slice-over-vec](rules/own-slice-over-vec.md)
Accept `&[T]` instead of `&Vec<T>`, and `&str` instead of `&String`.

### [own-cow-conditional](rules/own-cow-conditional.md)
Use `Cow<'a, T>` for conditional ownership.

### [own-arc-shared](rules/own-arc-shared.md)
Use `Arc<T>` for thread-safe shared ownership.

### [own-rc-single-thread](rules/own-rc-single-thread.md)
Use `Rc<T>` for single-threaded sharing.

### [own-refcell-interior](rules/own-refcell-interior.md)
Use `RefCell<T>` for interior mutability in single-threaded context.

### [own-mutex-interior](rules/own-mutex-interior.md)
Use `Mutex<T>` for interior mutability in multi-threaded context.

### [own-rwlock-readers](rules/own-rwlock-readers.md)
Use `RwLock<T>` when reads dominate writes.

### [own-copy-small](rules/own-copy-small.md)
Derive `Copy` for small, trivial types.

### [own-clone-explicit](rules/own-clone-explicit.md)
Make `Clone` explicit, avoid implicit copies.

### [own-move-large](rules/own-move-large.md)
Move large data instead of cloning.

### [own-lifetime-elision](rules/own-lifetime-elision.md)
Rely on lifetime elision when possible.
