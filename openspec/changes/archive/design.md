# Design: init-rust-skills

## Architecture

We will implement a granular skill architecture within the `.agents/skills` directory. Each category from the `rust-skills` repository will be represented as a standalone skill.

### Directory Structure

```
.agents/
└── skills/
    ├── ownership-borrowing/
    │   └── SKILL.md
    ├── error-handling/
    │   └── SKILL.md
    ├── memory-optimization/
    │   └── SKILL.md
    ├── api-design/
    │   └── SKILL.md
    ├── async-await/
    │   └── SKILL.md
    ├── compiler-optimization/
    │   └── SKILL.md
    ├── naming-conventions/
    │   └── SKILL.md
    ├── type-safety/
    │   └── SKILL.md
    ├── testing/
    │   └── SKILL.md
    ├── documentation/
    │   └── SKILL.md
    ├── performance-patterns/
    │   └── SKILL.md
    ├── project-structure/
    │   └── SKILL.md
    ├── clippy-linting/
    │   └── SKILL.md
    └── anti-patterns/
        └── SKILL.md
```

### agents.md index

The root `agents.md` will follow this format:

```markdown
# Agent Skills Index

## Rust Best Practices
- [Ownership & Borrowing](.agents/skills/ownership-borrowing/SKILL.md)
- [Error Handling](.agents/skills/error-handling/SKILL.md)
...
```

## Content Mapping

Each `SKILL.md` will include:
1. `---` logic with name and description.
2. `## Purpose` section.
3. `## Rules` section with rules from the category.
4. Each rule includes:
   - Header with rule ID (e.g., `own-borrow-over-clone`).
   - Short description.
   - Good/Bad examples (compact).

## Design Decisions

- **Granularity**: Decided on 14 skills vs 1 master skill to prevent context pollution. Agents can load only the relevant skill (e.g., loading `async-await` only when working on async code).
- **Tooling**: Use `serena` tools exclusively for file creation.
