# Design: Skills Compliance Fixes

## Component Diagram
- Modules: `src/main.rs`, `src/config.rs`, `src/ui.rs`, `src/opencode.rs`, `src/phases.rs`
- Strategy pattern for error bubbling: We avoid `expect`/`unwrap` and use `Result<T, Box<dyn std::error::Error>>` for operations inside `apply_config`.
- Testing architecture: Re-align `build_sdd_apply_summary_returns_subagent_style_lines` string checking to verify exact matches from `sdd-init`.

## Interfaces
- **Config & I/O Mod**: Returning `Result<T, Box<dyn std::error::Error>>` uniformly for all `apply_config` operations where missing directories might cause a panic.
- **Phase Definitions**: `SddPhase::from_key` is completely removed since parsing is unused by the application.

## Memory & State Rules
- No structural changes to state tracking (`App`, `ConfigStore`).

## Decisions
1. **Decision**: Bubble errors instead of silently handling them.
   - **Why**: Propagating `Box<dyn std::error::Error>` correctly passes errors up to `src/main.rs`.
2. **Decision**: Remove `from_key`.
   - **Why**: Dead code triggers `clippy` and creates technical debt. Let the compiler optimize code out.
3. **Decision**: Add basic `///` documentation blocks.
   - **Why**: Enhances IDE autosuggestions and satisfies standard documentation checks.

## Alternatives Considered
- Refactoring `build_sdd_apply_summary` to take a struct rather than returning strings. Rejected because it exceeds the scope.
