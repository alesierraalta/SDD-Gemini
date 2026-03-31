# Specs: init-rust-skills

## Requirements

### R1: Standard Structure
The implementation MUST follow the standard `.agents` and `agents.md` index pattern for AI agents.

### R2: Categorized Skills
Skills MUST be split into the 14 categories defined in the `rust-skills` repository to ensure granular loading.

### R3: Descriptive Content
Each `SKILL.md` MUST contain a description of the category and the specific rules with their "Why", "Bad", and "Good" summaries (compacted).

## Scenarios

### S1: Agent Skill Discovery
**Given** the project has been initialized with the `.agents` structure.
**When** an agent performs a recursive search for skills.
**Then** it MUST find exactly 14 directories in `.agents/skills/`.
**And** each directory MUST contain a `SKILL.md`.

### S2: Index Integrity
**Given** the `agents.md` file in the root.
**When** the agent reads the index.
**Then** it MUST contain links for all 14 skills:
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
