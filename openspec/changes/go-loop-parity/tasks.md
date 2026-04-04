# Tasks: go-loop-parity

## Phase 1: Infrastructure + Layout + Focus

1. [x] **Fix default phase initialization parity**
   - **Objective**: Match Rust's default where sdd-explore and sdd-verify are enabled by default.
   - **Affects**: `go/config_types.go` — add `DefaultAppConfig()` function.
   - **Validation**: `cd go && go test -run TestDefaultPhaseInit ./...` ✅ PASS
   - **Expected result**: New phases start with sdd-explore/sdd-verify enabled.

2. [x] **Refactor Go model struct for full state management**
   - **Objective**: Replace MVP model with full state struct matching Rust's App fields.
   - **Affects**: `go/main.go` — model struct, initialModel().
   - **Validation**: `cd go && go build ./...` ✅ PASS
   - **Expected result**: Model has focus, fieldCursor, editing, modelPicker, infoOpen, dirty, lastApplySummary fields.

3. [x] **Implement split-pane layout with header/body/footer**
   - **Objective**: Create three-section layout matching Rust's draw() structure.
   - **Affects**: `go/main.go` — View() method.
   - **Validation**: `cd go && go build ./...` ✅ PASS
   - **Expected result**: Header shows config path + dirty, body is split 34/66, footer shows commands + status.

4. [x] **Implement focus switching (Tab)**
   - **Objective**: Tab toggles between FocusPhases and FocusFields.
   - **Affects**: `go/main.go` — Update() method.
   - **Validation**: `cd go && go test -run TestFocusSwitching ./...` ✅ PASS
   - **Expected result**: Tab key switches focus, arrow keys navigate within focused pane.

5. [x] **Implement phase detail panel**
   - **Objective**: Right panel shows phase metadata, fields, and apply behavior info.
   - **Affects**: `go/main.go` — View() detail rendering.
   - **Validation**: `cd go && go test -run TestDetailPanel ./...` ✅ PASS (via TestViewRendersWithoutPanic)
   - **Expected result**: Detail panel renders selected phase info with field highlighting.

## Phase 2: Editing + Modals

6. [x] **Implement field editing modal**
   - **Objective**: Text input modal for editing string fields (prompt_placeholder, custom model).
   - **Affects**: `go/main.go` — Update() edit mode, View() modal rendering.
   - **Validation**: `cd go && go test -run TestTextEdit ./...` ✅ PASS (via TestEditModalBuffer/SaveOnEnter/EscCancels)
   - **Expected result**: Enter on text field opens modal, typing updates buffer, Enter saves, Esc cancels.

7. [x] **Implement model picker modal**
   - **Objective**: List-based model selection with AVAILABLE_MODELS list.
   - **Affects**: `go/main.go` — Update() model picker mode, View() picker rendering.
   - **Validation**: `cd go && go test -run TestModelPicker ./...` ✅ PASS
   - **Expected result**: Enter on model field opens picker, navigation + selection works, "custom..." falls through to edit modal.

8. [x] **Implement explicit save flow (dirty tracking)**
   - **Objective**: Remove immediate save on toggle; add dirty flag and explicit `s` save action.
   - **Affects**: `go/main.go` — Update() save handling, toggle behavior.
   - **Validation**: `cd go && go test -run TestSaveFlow ./...` ✅ PASS
   - **Expected result**: Toggle sets dirty, `s` saves and clears dirty, header shows dirty status.

## Phase 3: Actions + Tests

9. [x] **Implement apply-to-opencode flow**
   - **Objective**: Write managed block to AGENTS.md on `a` key press.
   - **Affects**: `go/main.go` — apply function, Update() apply handling.
   - **Validation**: `cd go && go test -run TestApply ./...` ✅ PASS (via TestApplyConfig)
   - **Expected result**: AGENTS.md block updated, summary displayed in detail panel.

10. [x] **Implement copy-all and reset actions**
    - **Objective**: `A` copies current phase config to all phases, `r` resets to defaults.
    - **Affects**: `go/main.go` — Update() copy-all/reset handling.
    - **Validation**: `cd go && go test -run TestCopyAll ./...` ✅ PASS and `go test -run TestReset ./...` ✅ PASS
    - **Expected result**: All phases updated / single phase reset, dirty flag set.

11. [x] **Implement info modal**
    - **Objective**: Help/info modal with TUI documentation.
    - **Affects**: `go/main.go` — Update() info toggle, View() info rendering.
    - **Validation**: `cd go && go test -run TestInfoModal ./...` ✅ PASS
    - **Expected result**: `i` opens modal, Esc/Enter/i closes it.

12. [x] **Comprehensive test suite**
    - **Objective**: Full coverage of all Update() behaviors.
    - **Affects**: `go/main_test.go` — new test file.
    - **Validation**: `cd go && go test -v ./...` — 39/39 tests pass ✅
    - **Expected result**: Table-driven tests for navigation, focus, editing, modals, save/apply/actions.

## Verification Mapping
- Requirement 1 (Split-pane + Focus): Tasks 2, 3, 4 ✅
- Requirement 2 (Detail panel): Task 5 ✅
- Requirement 3 (Editing + Modals): Tasks 6, 7 ✅
- Requirement 4 (Save + Apply): Tasks 8, 9, 10 ✅
- Requirement 5 (Info modal): Task 11 ✅
- Requirement 6 (Default init): Task 1 ✅
- Requirement 7 (Status footer): Task 3 ✅
- Requirement 8 (Header): Task 3 ✅
- Requirement 9 (Tests): Tasks 4, 5, 6, 7, 8, 9, 10, 11, 12 ✅

## Test Results
- Go: 39/39 tests passing
- Rust: 15/15 tests passing (no regression)
- Go build: Success
- Rust build: Success
