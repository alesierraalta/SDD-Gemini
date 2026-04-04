# Spec: go-loop-parity

## Requirement 1: Split-pane layout with focus management
The Go TUI MUST render a split-pane layout with a phases list on the left and a phase detail panel on the right, with focus switching between them.

### Scenario: Split-pane renders on startup
- **Given** the Go TUI starts.
- **When** the initial view is rendered.
- **Then** the body area is divided into two horizontal sections: phases list (~34%) and detail panel (~66%).

### Scenario: Tab switches focus between panes
- **Given** the Go TUI is running with focus on the phases list.
- **When** the user presses `Tab`.
- **Then** focus moves to the phase detail panel.
- **And** pressing `Tab` again moves focus back to the phases list.

### Scenario: Arrow keys navigate within focused pane
- **Given** focus is on the phases list.
- **When** the user presses `↑/k` or `↓/j`.
- **Then** the phase cursor moves up or down respectively, clamped to valid bounds.
- **And** when focus is on the detail panel, arrow keys move the field cursor.

## Requirement 2: Phase detail panel
The detail panel MUST show comprehensive information about the currently selected phase.

### Scenario: Detail panel shows phase metadata
- **Given** a phase is selected.
- **When** the detail panel is rendered.
- **Then** it displays: phase title, skill key, output label.

### Scenario: Detail panel shows editable fields
- **Given** a phase is selected.
- **When** the detail panel is rendered.
- **Then** it displays: Enabled status, Primary model, Fallback model, Prompt arg.

### Scenario: Detail panel shows apply behavior
- **Given** a phase is selected.
- **When** the detail panel is rendered.
- **Then** it shows the primary/fallback command templates, transport info, target roots, and phase mode.

## Requirement 3: Field editing and model picker
The Go TUI MUST support editing phase fields through modals.

### Scenario: Enter on Enabled field toggles the value
- **Given** focus is on the detail panel and the Enabled field is selected.
- **When** the user presses `Enter`.
- **Then** the enabled value toggles.
- **And** the dirty flag is set.

### Scenario: Enter on model field opens model picker
- **Given** focus is on the detail panel and Primary model or Fallback model is selected.
- **When** the user presses `Enter`.
- **Then** a model picker modal appears with available model options.
- **And** the cursor is positioned on the current value.

### Scenario: Model picker selection updates the field
- **Given** the model picker is open.
- **When** the user navigates with `↑/↓` and presses `Enter`.
- **Then** the selected model is applied to the field.
- **And** the dirty flag is set.
- **And** the modal closes.

### Scenario: Custom model option opens text edit
- **Given** the model picker is open and the cursor is on "custom...".
- **When** the user presses `Enter`.
- **Then** the model picker closes.
- **And** a text edit modal opens for entering a custom model name.

### Scenario: Text edit modal accepts input
- **Given** the text edit modal is open.
- **When** the user types characters.
- **Then** the buffer updates with each character.
- **And** pressing `Backspace` removes the last character.

### Scenario: Text edit modal saves on Enter
- **Given** the text edit modal is open with text in the buffer.
- **When** the user presses `Enter`.
- **Then** the buffer value is committed to the field.
- **And** the dirty flag is set.
- **And** the modal closes.

### Scenario: Esc cancels editing
- **Given** any modal (edit or model picker) is open.
- **When** the user presses `Esc`.
- **Then** the modal closes without saving.
- **And** the dirty flag is NOT set.

## Requirement 4: Explicit save and apply flows
The Go TUI MUST have explicit save and apply actions, not immediate save on toggle.

### Scenario: Save persists config to disk
- **Given** there are unsaved changes (dirty flag is true).
- **When** the user presses `s`.
- **Then** the config is written to disk.
- **And** the dirty flag is cleared.
- **And** a success status message is shown.

### Scenario: Apply writes AGENTS.md block
- **Given** the Go TUI is running.
- **When** the user presses `a`.
- **Then** the AGENTS.md managed block is updated with current phase assignments.
- **And** an apply summary is displayed in the detail panel.

### Scenario: Copy-all duplicates current phase config
- **Given** a phase is selected with specific configuration.
- **When** the user presses `A`.
- **Then** all phases receive the same configuration.
- **And** the dirty flag is set.

### Scenario: Reset restores default phase config
- **Given** a phase has been modified.
- **When** the user presses `r`.
- **Then** the phase is restored to its default values.
- **And** the dirty flag is set.

## Requirement 5: Info modal
The Go TUI MUST display a help/info modal.

### Scenario: Info modal opens with help text
- **Given** the Go TUI is running.
- **When** the user presses `i`.
- **Then** an info modal is displayed with TUI component descriptions and behavior documentation.

### Scenario: Info modal closes on Esc/Enter/i
- **Given** the info modal is open.
- **When** the user presses `Esc`, `Enter`, or `i`.
- **Then** the info modal closes.

## Requirement 6: Default phase initialization parity
The Go TUI MUST initialize phases with the same defaults as Rust.

### Scenario: sdd-explore and sdd-verify enabled by default
- **Given** no config file exists on disk.
- **When** the Go TUI starts.
- **Then** `sdd-explore` and `sdd-verify` phases have `Enabled: true`.
- **And** all other phases have `Enabled: false`.

## Requirement 7: Status footer
The Go TUI MUST show a footer with command help and status messages.

### Scenario: Footer shows command help
- **Given** the Go TUI is running.
- **When** the view is rendered.
- **Then** the footer displays: navigation keys, action keys (save, apply, copy-all, reset, quit).

### Scenario: Footer shows status message
- **Given** an action was performed (save, toggle, etc.).
- **When** the view is rendered.
- **Then** the footer shows the action's status message with appropriate styling.

## Requirement 8: Header with config info
The Go TUI MUST show a header with configuration path and dirty status.

### Scenario: Header shows config path and dirty flag
- **Given** the Go TUI is running.
- **When** the view is rendered.
- **Then** the header displays the config file path.
- **And** the header shows whether there are unsaved changes (dirty: yes/no).

## Requirement 9: Comprehensive test coverage
The Go TUI MUST have tests covering all key behaviors.

### Scenario: Model update tests pass for navigation
- **Given** the Go test suite.
- **When** running `go test ./...`.
- **Then** tests for phase cursor navigation pass.

### Scenario: Model update tests pass for focus switching
- **Given** the Go test suite.
- **When** running `go test ./...`.
- **Then** tests for Tab focus switching pass.

### Scenario: Model update tests pass for field editing
- **Given** the Go test suite.
- **When** running `go test ./...`.
- **Then** tests for field editing, model picker, and text edit pass.

### Scenario: Model update tests pass for save/apply
- **Given** the Go test suite.
- **When** running `go test ./...`.
- **Then** tests for save, apply, copy-all, and reset pass.

### Scenario: Default initialization tests pass
- **Given** the Go test suite.
- **When** running `go test ./...`.
- **Then** tests for default phase initialization (sdd-explore/sdd-verify enabled) pass.
