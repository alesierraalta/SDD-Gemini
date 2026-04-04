package main

import (
	"strings"
	"testing"

	tea "github.com/charmbracelet/bubbletea"
)

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

func newTestModel() model {
	m := initialModel()
	m.width = 120
	m.height = 40
	return m
}

func sendKey(m model, key string) model {
	res, _ := m.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune(key)})
	return res.(model)
}

func sendKeyEnter(m model) model {
	res, _ := m.Update(tea.KeyMsg{Type: tea.KeyEnter})
	return res.(model)
}

func sendKeyEsc(m model) model {
	res, _ := m.Update(tea.KeyMsg{Type: tea.KeyEsc})
	return res.(model)
}

func sendKeyTab(m model) model {
	res, _ := m.Update(tea.KeyMsg{Type: tea.KeyTab})
	return res.(model)
}

func sendKeyUp(m model) model {
	res, _ := m.Update(tea.KeyMsg{Type: tea.KeyUp})
	return res.(model)
}

func sendKeyDown(m model) model {
	res, _ := m.Update(tea.KeyMsg{Type: tea.KeyDown})
	return res.(model)
}

// ---------------------------------------------------------------------------
// Default initialization parity
// ---------------------------------------------------------------------------

func TestDefaultPhaseInit(t *testing.T) {
	cfg := DefaultAppConfig()

	// sdd-explore and sdd-verify should be enabled by default
	if !cfg.Phases["sdd-explore"].Enabled {
		t.Error("sdd-explore should be enabled by default")
	}
	if !cfg.Phases["sdd-verify"].Enabled {
		t.Error("sdd-verify should be enabled by default")
	}

	// All other phases should be disabled
	disabled := []string{"sdd-init", "sdd-propose", "sdd-spec", "sdd-design", "sdd-tasks", "sdd-apply", "sdd-archive"}
	for _, key := range disabled {
		if cfg.Phases[key].Enabled {
			t.Errorf("%s should be disabled by default", key)
		}
	}
}

func TestNormalizeAddsMissingPhases(t *testing.T) {
	cfg := &AppConfig{Phases: map[string]PhaseAssignment{}}
	cfg.Normalize()

	if len(cfg.Phases) != len(SddPhaseKeys) {
		t.Errorf("expected %d phases after normalize, got %d", len(SddPhaseKeys), len(cfg.Phases))
	}
}

// ---------------------------------------------------------------------------
// Phase cursor navigation
// ---------------------------------------------------------------------------

func TestPhaseCursorNavigation(t *testing.T) {
	tests := []struct {
		name     string
		startPos int
		key      func(model) model
		wantPos  int
	}{
		{"down from 0", 0, sendKeyDown, 1},
		{"up from 1", 1, sendKeyUp, 0},
		{"down at bottom", len(SddPhaseKeys) - 1, sendKeyDown, len(SddPhaseKeys) - 1},
		{"up at top", 0, sendKeyUp, 0},
		{"j from 0", 0, func(m model) model { return sendKey(m, "j") }, 1},
		{"k from 1", 1, func(m model) model { return sendKey(m, "k") }, 0},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			m := newTestModel()
			m.cursor = tt.startPos
			m = tt.key(m)
			if m.cursor != tt.wantPos {
				t.Errorf("cursor = %d, want %d", m.cursor, tt.wantPos)
			}
		})
	}
}

// ---------------------------------------------------------------------------
// Focus switching
// ---------------------------------------------------------------------------

func TestFocusSwitching(t *testing.T) {
	m := newTestModel()

	// Initial focus is on phases
	if m.focus != FocusPhases {
		t.Errorf("initial focus = %v, want %v", m.focus, FocusPhases)
	}

	// Tab switches to fields
	m = sendKeyTab(m)
	if m.focus != FocusFields {
		t.Errorf("after tab focus = %v, want %v", m.focus, FocusFields)
	}

	// Tab switches back to phases
	m = sendKeyTab(m)
	if m.focus != FocusPhases {
		t.Errorf("after second tab focus = %v, want %v", m.focus, FocusPhases)
	}
}

func TestArrowKeysInFieldsFocus(t *testing.T) {
	m := newTestModel()
	m.focus = FocusFields
	m.fieldCursor = 0

	// Down should move field cursor
	m = sendKeyDown(m)
	if m.fieldCursor != 1 {
		t.Errorf("field cursor = %d, want 1", m.fieldCursor)
	}

	// Up should move field cursor back
	m = sendKeyUp(m)
	if m.fieldCursor != 0 {
		t.Errorf("field cursor = %d, want 0", m.fieldCursor)
	}

	// Up at top should stay at 0
	m = sendKeyUp(m)
	if m.fieldCursor != 0 {
		t.Errorf("field cursor at top = %d, want 0", m.fieldCursor)
	}

	// Down at bottom should stay at bottom
	m.fieldCursor = len(allFields) - 1
	m = sendKeyDown(m)
	if m.fieldCursor != len(allFields)-1 {
		t.Errorf("field cursor at bottom = %d, want %d", m.fieldCursor, len(allFields)-1)
	}
}

// ---------------------------------------------------------------------------
// Field activation
// ---------------------------------------------------------------------------

func TestEnterOnPhasesFocusSwitchesToFields(t *testing.T) {
	m := newTestModel()
	m.focus = FocusPhases

	m = sendKeyEnter(m)

	if m.focus != FocusFields {
		t.Errorf("after enter focus = %v, want %v", m.focus, FocusFields)
	}
}

func TestToggleEnabledFromFields(t *testing.T) {
	m := newTestModel()
	m.focus = FocusFields
	m.fieldCursor = int(FieldEnabled)
	m.cursor = 0 // sdd-init

	// Ensure we know the starting state: force it to disabled
	phase := m.config.Assignment(SddPhaseKeys[0])
	phase.Enabled = false
	m.config.SetAssignment(SddPhaseKeys[0], phase)

	m = sendKeyEnter(m)

	if !m.dirty {
		t.Error("toggling enabled should set dirty flag")
	}

	phase = m.config.Assignment(SddPhaseKeys[0])
	if !phase.Enabled {
		t.Error("sdd-init should be enabled after toggle")
	}
}

// ---------------------------------------------------------------------------
// Model picker
// ---------------------------------------------------------------------------

func TestModelPickerOpensOnPrimaryModel(t *testing.T) {
	m := newTestModel()
	m.focus = FocusFields
	m.fieldCursor = int(FieldPrimaryModel)

	m = sendKeyEnter(m)

	if m.modelPicker == nil {
		t.Fatal("model picker should open on primary model field")
	}
	if m.modelPicker.Field != FieldPrimaryModel {
		t.Errorf("picker field = %v, want %v", m.modelPicker.Field, FieldPrimaryModel)
	}
}

func TestModelPickerNavigation(t *testing.T) {
	m := newTestModel()
	m.focus = FocusFields
	m.fieldCursor = int(FieldPrimaryModel)
	m = sendKeyEnter(m) // open picker

	// Default primary model for sdd-init is "gemini-3.1-pro-preview" at index 4
	if m.modelPicker.Cursor != 4 {
		t.Errorf("initial picker cursor = %d, want 4", m.modelPicker.Cursor)
	}

	// Navigate down
	m = sendKeyDown(m)
	if m.modelPicker.Cursor != 5 {
		t.Errorf("picker cursor after down = %d, want 5", m.modelPicker.Cursor)
	}

	// Navigate up
	m = sendKeyUp(m)
	if m.modelPicker.Cursor != 4 {
		t.Errorf("picker cursor after up = %d, want 4", m.modelPicker.Cursor)
	}
}

func TestModelPickerSelectionUpdatesField(t *testing.T) {
	m := newTestModel()
	m.focus = FocusFields
	m.fieldCursor = int(FieldPrimaryModel)
	m = sendKeyEnter(m) // open picker

	// Navigate to index 5 (gemini-3-pro-preview)
	m.modelPicker.Cursor = 5
	m = sendKeyEnter(m) // confirm

	if m.modelPicker != nil {
		t.Error("picker should close after selection")
	}

	phase := m.config.Assignment(SddPhaseKeys[0])
	if phase.PrimaryModel != "gemini-3-pro-preview" {
		t.Errorf("primary model = %s, want gemini-3-pro-preview", phase.PrimaryModel)
	}
	if !m.dirty {
		t.Error("model selection should set dirty flag")
	}
}

func TestModelPickerEscCancels(t *testing.T) {
	m := newTestModel()
	m.focus = FocusFields
	m.fieldCursor = int(FieldPrimaryModel)
	m = sendKeyEnter(m) // open picker

	m = sendKeyEsc(m)

	if m.modelPicker != nil {
		t.Error("picker should close on esc")
	}
	if m.dirty {
		t.Error("cancelling picker should NOT set dirty flag")
	}
}

func TestCustomModelOptionOpensEdit(t *testing.T) {
	m := newTestModel()
	m.focus = FocusFields
	m.fieldCursor = int(FieldPrimaryModel)
	m = sendKeyEnter(m) // open picker

	// Navigate to "custom..." (last option)
	m.modelPicker.Cursor = len(availableModels) - 1
	m = sendKeyEnter(m)

	if m.modelPicker != nil {
		t.Error("picker should close when custom is selected")
	}
	if m.editing == nil {
		t.Fatal("edit modal should open for custom model")
	}
	if m.editing.Field != FieldPrimaryModel {
		t.Errorf("edit field = %v, want %v", m.editing.Field, FieldPrimaryModel)
	}
}

// ---------------------------------------------------------------------------
// Text edit modal
// ---------------------------------------------------------------------------

func TestEditModalBuffer(t *testing.T) {
	m := newTestModel()
	m.startEdit(FieldPromptPlaceholder, "")

	// Type characters
	m = sendKey(m, "h")
	if m.editing.Buffer != "h" {
		t.Errorf("buffer = %q, want %q", m.editing.Buffer, "h")
	}

	m = sendKey(m, "i")
	if m.editing.Buffer != "hi" {
		t.Errorf("buffer = %q, want %q", m.editing.Buffer, "hi")
	}

	// Backspace
	m = sendKey(m, "backspace")
	if m.editing.Buffer != "h" {
		t.Errorf("buffer after backspace = %q, want %q", m.editing.Buffer, "h")
	}
}

func TestEditModalSaveOnEnter(t *testing.T) {
	m := newTestModel()
	m.focus = FocusFields
	m.fieldCursor = int(FieldPromptPlaceholder)
	m.startEdit(FieldPromptPlaceholder, "")

	m = sendKey(m, "t")
	m = sendKey(m, "e")
	m = sendKey(m, "s")
	m = sendKey(m, "t")

	m = sendKeyEnter(m)

	if m.editing != nil {
		t.Error("edit modal should close after enter")
	}
	if !m.dirty {
		t.Error("saving edit should set dirty flag")
	}

	phase := m.config.Assignment(SddPhaseKeys[0])
	if phase.PromptPlaceholder != "test" {
		t.Errorf("prompt = %q, want %q", phase.PromptPlaceholder, "test")
	}
}

func TestEditModalEscCancels(t *testing.T) {
	m := newTestModel()
	// The default prompt for sdd-init is " "
	defaultPrompt := m.config.Assignment(SddPhaseKeys[0]).PromptPlaceholder
	m.startEdit(FieldPromptPlaceholder, defaultPrompt)
	m = sendKey(m, "x") // modify buffer

	m = sendKeyEsc(m)

	if m.editing != nil {
		t.Error("edit modal should close on esc")
	}
	if m.dirty {
		t.Error("cancelling edit should NOT set dirty flag")
	}

	phase := m.config.Assignment(SddPhaseKeys[0])
	if phase.PromptPlaceholder != defaultPrompt {
		t.Errorf("prompt = %q, want %q (should be unchanged)", phase.PromptPlaceholder, defaultPrompt)
	}
}

// ---------------------------------------------------------------------------
// Save flow
// ---------------------------------------------------------------------------

func TestSaveFlow(t *testing.T) {
	m := newTestModel()

	// Make a change
	m.focus = FocusPhases
	m = sendKeyEnter(m) // switch to fields
	m = sendKeyEnter(m) // toggle enabled
	if !m.dirty {
		t.Fatal("toggle should set dirty")
	}

	// Save
	m = sendKey(m, "s")

	if m.dirty {
		t.Error("dirty flag should be cleared after save")
	}
	if !strings.Contains(strings.ToLower(m.status), "saved") {
		t.Errorf("status should mention save, got: %s", m.status)
	}
}

// ---------------------------------------------------------------------------
// Copy-all
// ---------------------------------------------------------------------------

func TestCopyAll(t *testing.T) {
	m := newTestModel()

	// Modify current phase
	m.focus = FocusFields
	m.fieldCursor = int(FieldPrimaryModel)
	m = sendKeyEnter(m) // open picker
	m.modelPicker.Cursor = 3 // flash-lite
	m = sendKeyEnter(m) // confirm

	// Copy all
	m = sendKey(m, "A")

	if !m.dirty {
		t.Error("copy-all should set dirty flag")
	}

	// Verify all phases have the same model
	for _, key := range SddPhaseKeys {
		phase := m.config.Assignment(key)
		if phase.PrimaryModel != "flash-lite" {
			t.Errorf("%s primary model = %s, want flash-lite", key, phase.PrimaryModel)
		}
	}
}

// ---------------------------------------------------------------------------
// Reset
// ---------------------------------------------------------------------------

func TestResetPhase(t *testing.T) {
	m := newTestModel()

	// Modify current phase
	m.focus = FocusFields
	m.fieldCursor = int(FieldPrimaryModel)
	m = sendKeyEnter(m)
	m.modelPicker.Cursor = 0 // auto
	m = sendKeyEnter(m)

	phase := m.config.Assignment(SddPhaseKeys[0])
	if phase.PrimaryModel != "auto" {
		t.Fatal("phase should be modified")
	}

	// Reset
	m = sendKey(m, "r")

	if !m.dirty {
		t.Error("reset should set dirty flag")
	}

	// Should be restored to defaults
	defaults := DefaultAppConfig()
	phase = m.config.Assignment(SddPhaseKeys[0])
	if phase.PrimaryModel != defaults.Phases[SddPhaseKeys[0]].PrimaryModel {
		t.Errorf("after reset primary = %s, want %s", phase.PrimaryModel, defaults.Phases[SddPhaseKeys[0]].PrimaryModel)
	}
}

// ---------------------------------------------------------------------------
// Info modal
// ---------------------------------------------------------------------------

func TestInfoModal(t *testing.T) {
	m := newTestModel()

	// Open info
	m = sendKey(m, "i")
	if !m.infoOpen {
		t.Error("info modal should open on i")
	}

	// Close with esc
	m = sendKeyEsc(m)
	if m.infoOpen {
		t.Error("info modal should close on esc")
	}

	// Open again
	m = sendKey(m, "i")
	if !m.infoOpen {
		t.Fatal("info modal should open again")
	}

	// Close with enter
	m = sendKeyEnter(m)
	if m.infoOpen {
		t.Error("info modal should close on enter")
	}

	// Open again
	m = sendKey(m, "i")
	// Close with i
	m = sendKey(m, "i")
	if m.infoOpen {
		t.Error("info modal should close on i")
	}
}

func TestInfoModalBlocksOtherKeys(t *testing.T) {
	m := newTestModel()
	m = sendKey(m, "i")

	// Navigation should not work while info is open
	m = sendKeyDown(m)
	if m.cursor != 0 {
		t.Error("cursor should not move while info modal is open")
	}

	// Tab should not work
	m = sendKeyTab(m)
	if m.focus != FocusPhases {
		t.Error("focus should not change while info modal is open")
	}
}

// ---------------------------------------------------------------------------
// Apply flow
// ---------------------------------------------------------------------------

func TestApplyConfig(t *testing.T) {
	// applyConfig writes to the real home directory AGENTS.md, so we test
	// the composable parts: renderAgentsBlock + replaceOrAppendBlock.
	// The integration of those parts is verified by TestReplaceOrAppendBlock.

	cfg := DefaultAppConfig()
	block := renderAgentsBlock(cfg)

	// Simulate applying to an existing file
	existing := "Some existing content\n"
	result := replaceOrAppendBlock(existing, block)

	if !strings.Contains(result, agentsStart) {
		t.Error("result should contain start marker")
	}
	if !strings.Contains(result, agentsEnd) {
		t.Error("result should contain end marker")
	}
	if !strings.Contains(result, "sdd-explore") {
		t.Error("result should mention enabled phase sdd-explore")
	}
	if !strings.Contains(result, "Some existing content") {
		t.Error("result should preserve existing content")
	}
}

func TestApplyConfigCreatesFile(t *testing.T) {
	// This test uses the real home directory path but we test the render function
	cfg := DefaultAppConfig()
	block := renderAgentsBlock(cfg)

	if !strings.Contains(block, agentsStart) {
		t.Error("block should contain start marker")
	}
	if !strings.Contains(block, agentsEnd) {
		t.Error("block should contain end marker")
	}
	if !strings.Contains(block, "sdd-explore") {
		t.Error("block should mention sdd-explore (enabled by default)")
	}
	if !strings.Contains(block, "sdd-verify") {
		t.Error("block should mention sdd-verify (enabled by default)")
	}
}

func TestReplaceOrAppendBlock(t *testing.T) {
	existing := "Header content\n<!-- sdd-gemini-phase-terminal:start -->\nold block\n<!-- sdd-gemini-phase-terminal:end -->\nFooter content"
	newBlock := "<!-- sdd-gemini-phase-terminal:start -->\nnew block\n<!-- sdd-gemini-phase-terminal:end -->"

	result := replaceOrAppendBlock(existing, newBlock)

	if !strings.Contains(result, "new block") {
		t.Error("result should contain new block")
	}
	if strings.Contains(result, "old block") {
		t.Error("result should NOT contain old block")
	}
	if !strings.Contains(result, "Header content") {
		t.Error("result should preserve content before block")
	}
	if !strings.Contains(result, "Footer content") {
		t.Error("result should preserve content after block")
	}
}

func TestReplaceOrAppendAppends(t *testing.T) {
	existing := "Just some content without markers\n"
	newBlock := "<!-- sdd-gemini-phase-terminal:start -->\nblock\n<!-- sdd-gemini-phase-terminal:end -->"

	result := replaceOrAppendBlock(existing, newBlock)

	if !strings.Contains(result, "Just some content") {
		t.Error("result should preserve existing content")
	}
	if !strings.Contains(result, "block") {
		t.Error("result should contain appended block")
	}
}

// ---------------------------------------------------------------------------
// View rendering (basic smoke tests)
// ---------------------------------------------------------------------------

func TestViewRendersWithoutPanic(t *testing.T) {
	m := newTestModel()
	view := m.View()

	if view == "" {
		t.Error("view should not be empty")
	}
	if !strings.Contains(view, "SDD Phases") {
		t.Error("view should contain 'SDD Phases'")
	}
	if !strings.Contains(view, "Phase Detail") {
		t.Error("view should contain 'Phase Detail'")
	}
}

func TestViewShowsDirtyStatus(t *testing.T) {
	m := newTestModel()
	m.dirty = true
	view := m.View()

	if !strings.Contains(view, "yes") {
		t.Error("view should show 'yes' for dirty status")
	}
}

func TestViewShowsCleanStatus(t *testing.T) {
	m := newTestModel()
	m.dirty = false
	view := m.View()

	if !strings.Contains(view, "no") {
		t.Error("view should show 'no' for clean status")
	}
}

func TestViewRendersInfoModal(t *testing.T) {
	m := newTestModel()
	m = sendKey(m, "i")
	view := m.View()

	if !strings.Contains(view, "TUI Component Descriptions") {
		t.Error("view should contain info modal content")
	}
}

func TestViewRendersModelPicker(t *testing.T) {
	m := newTestModel()
	m.focus = FocusFields
	m.fieldCursor = int(FieldPrimaryModel)
	m = sendKeyEnter(m) // open picker
	view := m.View()

	if !strings.Contains(view, "Select Primary model") {
		t.Error("view should contain model picker title")
	}
	if !strings.Contains(view, "gemini-3.1-pro-preview") {
		t.Error("view should contain model options")
	}
}

func TestViewRendersEditModal(t *testing.T) {
	m := newTestModel()
	m.startEdit(FieldPromptPlaceholder, "test buffer")
	view := m.View()

	if !strings.Contains(view, "Editing Prompt arg") {
		t.Error("view should contain edit modal title")
	}
	if !strings.Contains(view, "test buffer") {
		t.Error("view should contain edit buffer")
	}
}

// ---------------------------------------------------------------------------
// Config parity
// ---------------------------------------------------------------------------

func TestConfigParityWithRust(t *testing.T) {
	// This test is covered by config_test.go's TestConfigParity.
	// Here we just verify the Assignment/Normalize helpers work correctly.
	cfg := &AppConfig{Phases: map[string]PhaseAssignment{
		"sdd-init": {
			Enabled:           true,
			PrimaryModel:      "gemini-3.1-pro-preview",
			FallbackModel:     "gemini-3-flash-preview",
			PromptPlaceholder: " ",
			UseStdinHandoff:   true,
		},
	}}
	cfg.Normalize()

	// Verify Assignment returns correct value for existing key
	assignment := cfg.Assignment("sdd-init")
	if assignment.PrimaryModel != "gemini-3.1-pro-preview" {
		t.Errorf("Expected primary_model 'gemini-3.1-pro-preview', got %s", assignment.PrimaryModel)
	}

	// Verify Assignment returns default for missing key
	missing := cfg.Assignment("sdd-explore")
	if missing.Enabled != true {
		t.Errorf("sdd-explore default should be enabled")
	}
}
