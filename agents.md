# Agent Skills Reference

## Repository Code Index

| Path | Purpose |
|------|---------|
| `src/` | **Core Logic**: Rust source code for the terminal utility. |
| `src/main.rs` | Entry point, TUI main loop, and global state initialization. |
| `src/ui.rs` | TUI views, Ratatui components, and interactive event handling. |
| `src/config.rs` | Project and global configuration management (load/save/sync). |
| `src/phases.rs` | SDD phase definitions, metadata, and phase-specific transition logic. |
| `.agents/skills/` | **Rule Engine**: 14 granular Rust best practice skills for AI agents. |
| `agents.md` | **Agent Documentation**: Repository index and auto-invoke mappings. |
| `openspec/` | **SDD Management**: Change flow artifacts (proposals, specs, design, tasks). |
| `openspec/changes/` | Directory for active implementation changes. |
| `openspec/changes/archive/` | Historical archive for verified and completed changes. |
| `.atl/` | **Internal Infra**: SDD skill registry and metadata for persistence. |
| `USER_MANUAL.md` | Comprehensive user guide for terminal operation. |

## Auto-invoke Skills

When performing these actions, ALWAYS invoke the corresponding skill FIRST:

| Action                                                                        | Skill                    |
| ----------------------------------------------------------------------------- | ------------------------ |
| Working with Ownership, Borrowing, Smart Pointers, or Lifetimes               | `ownership-borrowing`    |
| Implementing Error Handling, Results, Panics, or Custom Errors                | `error-handling`         |
| Optimizing memory usage, reducing allocations, or boxing large types           | `memory-optimization`    |
| Designing public APIs, implementing Builder pattern, or extension traits      | `api-design`             |
| Working with Async/Await, Tokio runtime, channels, or select!                 | `async-await`            |
| Fine-tuning compiler optimizations, inlining, or LTO                          | `compiler-optimization`  |
| Reviewing naming conventions, code style, or Rust idioms                      | `naming-conventions`     |
| Modeling domains with Types, Enums, Newtypes, or PhantomData                 | `type-safety`            |
| Writing unit, integration, property-based or async tests                      | `testing`                |
| Writing doc comments, creating examples, or structuring crate docs           | `documentation`           |
| Implementing high-performance patterns, lazy iterators, or profiling          | `performance-patterns`   |
| Organizing project structure, modules, binaries, or workspaces                | `project-structure`      |
| Configuring Clippy, Workspace lints, or fixing complex lint warnings          | `clippy-linting`         |
| Identifying and refactoring Rust anti-patterns or common pitfalls             | `anti-patterns`          |

## Skills Index

- [Ownership & Borrowing](.agents/skills/ownership-borrowing/SKILL.md)
- [Error Handling](.agents/skills/error-handling/SKILL.md)
- [Memory Optimization](.agents/skills/memory-optimization/SKILL.md)
- [API Design](.agents/skills/api-design/SKILL.md)
- [Async/Await](.agents/skills/async-await/SKILL.md)
- [Compiler Optimization](.agents/skills/compiler-optimization/SKILL.md)
- [Naming Conventions](.agents/skills/naming-conventions/SKILL.md)
- [Type Safety](.agents/skills/type-safety/SKILL.md)
- [Testing](.agents/skills/testing/SKILL.md)
- [Documentation](.agents/skills/documentation/SKILL.md)
- [Performance Patterns](.agents/skills/performance-patterns/SKILL.md)
- [Project Structure](.agents/skills/project-structure/SKILL.md)
- [Clippy & Linting](.agents/skills/clippy-linting/SKILL.md)
- [Anti-patterns](.agents/skills/anti-patterns/SKILL.md)
