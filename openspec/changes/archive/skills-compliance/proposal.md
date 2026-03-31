# Proposal: Skills Compliance Fixes

## Intent
The project currently violates 4 core AI agent skills defined in `agents.md`: clippy-linting, testing, documentation, and error-handling. This change aims to bring the codebase up to full parity with these standards to ensure robustness and AI-compatibility.

## Scope

### In Scope
- Resolve all `cargo clippy` warnings (e.g., unused `SddPhase::from_key` function).
- Fix failing tests (e.g., `build_sdd_apply_summary_returns_subagent_style_lines` in `src/ui.rs`).
- Add basic `///` documentation to all public module-level constructs.
- Replace unstructured `.unwrap()` calls with proper error propagation (`Box<dyn std::error::Error>`) in `src/opencode.rs` and `src/ui.rs`.

### Out of Scope
- Major architectural refactoring.
- Adding new features.
- Creating comprehensive module-level overview docs (only basic structural docs are in scope).

## Approach
Comprehensive Fix Pass: We will address all 4 areas in a single iteration. `unwrap()` will be replaced with `?` where possible. Missing docs will be added inline. Compiling with `cargo clippy -- -D warnings` and `cargo test` will act as the validation barrier.

## Affected Areas

| Area | Impact | Description |
|------|--------|-------------|
| `src/phases.rs` | Modified | Remove unused `from_key` function |
| `src/ui.rs` | Modified | Fix line 1148 test assertion, replace unwraps, add docs |
| `src/opencode.rs` | Modified | Replace file I/O unwraps with `?`, add docs |
| `src/config.rs` | Modified | Add missing structural docs |
| `src/main.rs` | Modified | Add missing structural docs |

## Risks

| Risk | Likelihood | Mitigation |
|------|------------|------------|
| Broken Event Handlers | Medium | Carefully return `Result` from handlers without changing logic flow |
| Test Regression | Low | Validate test changes locally against expected outputs |

## Rollback Plan
Since the changes affect non-functional attributes (docs, lints), a standard `git revert` of the commit will cleanly restore the original state without breaking existing logic functionality.

## Dependencies
- Rust toolchain (`cargo clippy`, `cargo test`)

## Success Criteria
- [ ] `cargo clippy -- -D warnings` passes completely.
- [ ] `cargo test` passes completely without panics.
- [ ] `grep -r "///" src/` shows doc coverage for public items.
- [ ] Minimal/Zero occurrences of `.unwrap()` in source files (except tests).
