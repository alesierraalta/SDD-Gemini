---
name: project-structure
description: guidelines for organizing crates and modules.
---

## Purpose
Structure projects for clarity and scalability.

## Rules

### [proj-lib-main-split](rules/proj-lib-main-split.md)
Keep logic in `lib.rs`, and keep `main.rs` as a thin wrapper.

### [proj-mod-by-feature](rules/proj-mod-by-feature.md)
Group code by feature (domain) rather than by type (models/controllers).

### [proj-flat-small](rules/proj-flat-small.md)
Keep the module hierarchy shallow for smaller projects.

### [proj-mod-rs-dir](rules/proj-mod-rs-dir.md)
Utilize `mod.rs` when grouping related files into a directory.

### [proj-pub-crate-internal](rules/proj-pub-crate-internal.md)
Restrict visibility within the crate using `pub(crate)`.

### [proj-pub-super-parent](rules/proj-pub-super-parent.md)
Restrict visibility to parent modules using `pub(super)`.

### [proj-pub-use-reexport](rules/proj-pub-use-reexport.md)
Craft a clean public API surface via `pub use` re-exports.

### [proj-prelude-module](rules/proj-prelude-module.md)
Offer a `prelude` module for easy import of essential items.

### [proj-bin-dir](rules/proj-bin-dir.md)
Organize multiple binaries within the `src/bin/` directory.

### [proj-workspace-large](rules/proj-workspace-large.md)
Use Cargo workspaces to manage large, multi-crate systems.

### [proj-workspace-deps](rules/proj-workspace-deps.md)
Inherit dependencies from the root workspace to maintain consistency.
