# Proposal: go-loop-parity

## Intent
Bring the Go Bubble Tea TUI to functional parity with the Rust Ratatui implementation, matching the full application cycle including split-pane layout, focus management, field editing, model picker, explicit save/apply flows, dirty tracking, and info modal.

## Why
The current Go MVP (`go/main.go`) only supports phase navigation and enabled toggle with immediate save. The Rust TUI (`rust/src/ui.rs`) provides a rich multi-state interface with:
- Split-pane body (34% phases list / 66% phase detail)
- Focus switching between phases and fields via Tab
- Field editing (primary_model, fallback_model, prompt_placeholder)
- Model picker modal for selecting from available models
- Explicit save (`s`) and apply (`a`) flows with dirty tracking
- Copy-all (`A`) and reset (`r`) actions
- Info modal (`i`) with help/documentation
- Apply summary display in detail panel

Users need the Go implementation to provide the same operational capabilities as Rust.

## Scope
### In scope
- Go TUI: split-pane layout with lipgloss
- Focus model (phases/fields) with Tab switching
- Phase detail panel showing all fields + apply behavior info
- Field editing modal (text input)
- Model picker modal (list selection)
- Dirty tracking and explicit save flow
- Apply-to-opencode equivalent (write AGENTS.md block)
- Copy-all and reset actions
- Info modal
- Status footer with command help
- Default phase initialization matching Rust (sdd-explore/sdd-verify enabled)
- Comprehensive Bubble Tea model tests

### Out of scope
- Pixel-perfect visual parity (different rendering engines)
- OpenCode skill file manipulation (complex file I/O, defer to separate change)
- Mouse support

## Approach
Incremental implementation in 3 slices:
1. **Layout + Focus + Detail**: Split-pane, focus switching, read-only detail panel, default phase parity
2. **Editing + Modals**: Field editing, model picker, dirty tracking, explicit save
3. **Actions + Tests**: Apply flow, copy-all, reset, info modal, comprehensive test suite

## Rollback Plan
If any slice breaks existing Go functionality, revert the slice and keep previous working state. Each slice is independently testable.

## Affected modules
- `go/main.go` — primary TUI implementation (major rewrite)
- `go/config_types.go` — default phase initialization fix
- `go/config_test.go` — additional model tests
- `go/main_test.go` — new comprehensive test file
