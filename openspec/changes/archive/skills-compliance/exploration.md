## Exploration: Review and fix skills compliance

### Current State
- **Clippy**: Gives unused associated function warning for `SddPhase::from_key` in `src/phases.rs` line 86.
- **Tests**: A single test `build_sdd_apply_summary_returns_subagent_style_lines` fails in `src/ui.rs` line 1148 because the enabled phases list doesn't match the test assertion string exactly (string discrepancy in enabled phases).
- **Docs**: Project completely lacks standard `///` documentation for public structs, enums, and functions causing violation of the `documentation` skill.
- **Unwrap usages**: `src/opencode.rs` and `src/ui.rs` overuse `.unwrap()` for IO operations and event handling, violating the `error-handling` skill.

### Affected Areas
- `src/phases.rs` — Contains unused `from_key` method
- `src/ui.rs` — Failing test; unwrap usage in event handling; missing docs
- `src/opencode.rs` — Unwrap usage across file IO and directory generation; missing docs
- `src/config.rs`, `src/main.rs` — Missing docs 

### Approaches
1. **Comprehensive Fix Pass (Recommended)** — Address all identified skills violations in a single change.
   - Pros: Directly fulfills the request; brings the codebase up to parity with all agent skills immediately.
   - Cons: Touches multiple files at once.
   - Effort: Medium

2. **Gradual Refactor** — Create separate changes for error handling, docs, and linting/testing.
   - Pros: Easier to review and avoids merge conflicts.
   - Cons: Slower, takes multiple SDD cycles.
   - Effort: Medium

### Recommendation
Proceed with the Comprehensive Fix Pass. The codebase is small enough (5 source files) that adding docs, replacing `unwrap` with `?` (bubbling up `Box<dyn std::error::Error>`), removing `from_key`, and fixing the test string assertion can be done efficiently in one iteration while preserving overall safety and design.

### Risks
- Moving from `unwrap` to `Result` might require refactoring some function signatures (e.g., event handlers).
- Fixing the test requires aligning the `AppConfig::default()` expectations with the test's hardcoded strings.

### Ready for Proposal
Yes — the fixes are straightforward and the scope is fully mapped. The next step is `sdd propose "skills-compliance"`.
