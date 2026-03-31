# Proposal: init-rust-skills

## Intent

The goal is to enhance the AI agent's effectiveness when working on this Rust project by providing it with a comprehensive set of 179 Rust-specific rules, categorized into 14 granular skills. This follows the standard for `.agents` and `agents.md`.

## Scope

### In Scope
- Create `.agents/skills` directory.
- Create 14 separate skills (Ownership, Error Handling, Memory, API Design, Async, etc.).
- Each skill will have a `SKILL.md` with relevant best practices.
- Create `agents.md` in the project root as a central index.

### Out of Scope
- Implementing custom project logic.
- Setting up CI/CD pipelines (other than verification).

## Approach

High-level technical approach:
1. Initialize `.agents` structure using `serena` tools.
2. Populate `SKILL.md` files with rules sourced from `rust-skills` GitHub.
3. Generate `agents.md` pointing to these skills.
4. Verify structure and readability.

## Affected Areas

| Area | Impact | Description |
|------|--------|-------------|
| `.agents/skills/*` | New | All categorized skill files |
| `agents.md` | New | Central index for agent skills |

## Risks

| Risk | Likelihood | Mitigation |
|------|------------|------------|
| Rule duplication | Low | Categories are distinct (Ownership vs Error Handling) |
| Large context overhead | Med | Granular skills allow loading only what's needed |

## Rollback Plan

Remove the `.agents` directory and the `agents.md` file.

## Success Criteria

- [ ] `.agents/skills` contains 14 directories with `SKILL.md`.
- [ ] `agents.md` exists and lists all 14 skills with correct paths.
- [ ] Project still compiles/passes basic checks.
