# Tasks: Skills Compliance Fixes

## Implementation Checklist

### Phase 1: Clippy & Tests 
- [ ] Read `src/phases.rs` and identify `from_key`.
- [ ] Remove `from_key` method entirely.
- [ ] Open `src/ui.rs` and find testing at line 1148. Refactor the string check `enabled phases:` to match actual behavior instead of hardcoded `sdd-init`.
- [ ] Run `cargo test` and `cargo clippy -- -D warnings` to verify.

### Phase 2: Error Handling 
- [ ] Find explicit `unwrap()` in `src/opencode.rs` and bubble using `?`.
- [ ] Find explicit `unwrap()` in `src/ui.rs` (if not in tests) and handle them properly.

### Phase 3: Documentation
- [ ] Add `///` docs to `App` struct, `AppConfig`, `SddPhase` definitions.
- [ ] Add `///` docs to `apply_config` and `render_apply_status` functions.

### Phase 4: Validation
- [ ] Run `cargo check / clippy / test` to verify full zero warnings and zero panics.
