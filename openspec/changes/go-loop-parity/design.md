# Design: go-loop-parity

## Architecture

### Model State Machine
The Go `model` struct will track these states:
```
Model
├── config *AppConfig
├── cursor int (phase cursor)
├── fieldCursor int (detail field cursor)
├── focus Focus (phases | fields)
├── editing *EditState (text edit modal)
├── modelPicker *ModelPickerState (model selection modal)
├── infoOpen bool
├── dirty bool
├── status string
├── lastApplySummary string
├── width int
└── height int
```

### Focus Enum
```go
type Focus int
const (
    FocusPhases Focus = iota
    FocusFields
)
```

### EditState
```go
type EditState struct {
    Field  Field
    Buffer string
}
```

### ModelPickerState
```go
type ModelPickerState struct {
    Field  Field
    Cursor int
}
```

### Field Enum
```go
type Field int
const (
    FieldEnabled Field = iota
    FieldPrimaryModel
    FieldFallbackModel
    FieldPromptPlaceholder
)
```

## Key Handling Flow
```
KeyMsg → switch on msg.String()
├── "q", "ctrl+c" → Quit
├── "tab" → Toggle focus (phases ↔ fields)
├── "up"/"k" → Move cursor in focused pane
├── "down"/"j" → Move cursor in focused pane
├── "enter" → Activate field / confirm modal
├── "esc" → Cancel modal / close info
├── "s" → Save config
├── "a" → Apply to AGENTS.md
├── "A" → Copy-all
├── "r" → Reset phase
├── "i" → Toggle info modal
└── (edit mode) → char input, backspace
```

## Layout Strategy
Using lipgloss for split-pane:
- Header: fixed height with config path + dirty flag
- Body: `lipgloss.JoinHorizontal` with 34%/66% ratio
- Footer: fixed height with command help + status
- Modals: centered box rendered over body

## Default Initialization
Match Rust's `default_assignment_for`:
- `sdd-explore` → Enabled: true
- `sdd-verify` → Enabled: true
- All others → Enabled: false

## Apply Flow
Go equivalent of Rust's `apply_config`:
1. Read existing AGENTS.md
2. Replace managed block between markers
3. Write back to disk
4. Store summary for display

## Testing Strategy
Table-driven tests for:
- Cursor navigation (phase + field)
- Focus switching
- Field activation
- Model picker selection
- Text edit buffer
- Save/apply/copy-all/reset
- Default initialization
