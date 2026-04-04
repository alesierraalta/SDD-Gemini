package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
)

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

const (
	agentsStart = "<!-- sdd-gemini-phase-terminal:start -->"
	agentsEnd   = "<!-- sdd-gemini-phase-terminal:end -->"
)

var availableModels = []string{
	"auto",
	"pro",
	"flash",
	"flash-lite",
	"gemini-3.1-pro-preview",
	"gemini-3-pro-preview",
	"gemini-3-flash-preview",
	"gemini-2.5-pro",
	"gemini-2.5-flash",
	"custom...",
}

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

type Focus int

const (
	FocusPhases Focus = iota
	FocusFields
)

type Field int

const (
	FieldEnabled Field = iota
	FieldPrimaryModel
	FieldFallbackModel
	FieldPromptPlaceholder
)

var allFields = []Field{
	FieldEnabled,
	FieldPrimaryModel,
	FieldFallbackModel,
	FieldPromptPlaceholder,
}

func (f Field) Label() string {
	switch f {
	case FieldEnabled:
		return "Enabled"
	case FieldPrimaryModel:
		return "Primary model"
	case FieldFallbackModel:
		return "Fallback model"
	case FieldPromptPlaceholder:
		return "Prompt arg"
	default:
		return ""
	}
}

type EditState struct {
	Field  Field
	Buffer string
}

type ModelPickerState struct {
	Field  Field
	Cursor int
}

type model struct {
	config           *AppConfig
	configPath       string
	cursor           int // phase cursor
	fieldCursor      int
	focus            Focus
	editing          *EditState
	modelPicker      *ModelPickerState
	infoOpen         bool
	dirty            bool
	status           string
	lastApplySummary string
	width            int
	height           int
}

// ---------------------------------------------------------------------------
// Styles
// ---------------------------------------------------------------------------

var (
	titleStyle = lipgloss.NewStyle().
			Bold(true).
			Foreground(lipgloss.Color("#00FFFF")).
			MarginBottom(0)

	headerBorderStyle = lipgloss.NewStyle().
				BorderStyle(lipgloss.NormalBorder()).
				BorderForeground(lipgloss.Color("#008888")).
				Padding(0, 1)

	phaseListBorderStyle = lipgloss.NewStyle().
				BorderStyle(lipgloss.NormalBorder()).
				BorderForeground(lipgloss.Color("#008888")).
				Padding(0, 1).
				Width(0) // width set dynamically

	detailBorderStyle = lipgloss.NewStyle().
				BorderStyle(lipgloss.NormalBorder()).
				BorderForeground(lipgloss.Color("#008888")).
				Padding(0, 1)

	footerBorderStyle = lipgloss.NewStyle().
				BorderStyle(lipgloss.NormalBorder()).
				BorderForeground(lipgloss.Color("#008888")).
				Padding(0, 1)

	phaseStyle = lipgloss.NewStyle().Foreground(lipgloss.Color("#FFFFFF"))

	selectedStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#FFFF00")).
			Bold(true)

	statusOnStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#00FF00")).
			Bold(true)

	statusOffStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#FF0000")).
			Bold(true)

	footerStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#808080"))

	modalBorderStyle = lipgloss.NewStyle().
				BorderStyle(lipgloss.NormalBorder()).
				BorderForeground(lipgloss.Color("#FFFF00")).
				Padding(1, 2)

	infoBorderStyle = lipgloss.NewStyle().
			BorderStyle(lipgloss.NormalBorder()).
			BorderForeground(lipgloss.Color("#FFFF00")).
			Padding(1, 2)

	highlightStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("#FFFF00")).
			Bold(true)

	cyanStyle    = lipgloss.NewStyle().Foreground(lipgloss.Color("#00FFFF"))
	blueStyle    = lipgloss.NewStyle().Foreground(lipgloss.Color("#4488FF"))
	magentaStyle = lipgloss.NewStyle().Foreground(lipgloss.Color("#FF00FF"))
	greenStyle   = lipgloss.NewStyle().Foreground(lipgloss.Color("#00FF00"))
	grayStyle    = lipgloss.NewStyle().Foreground(lipgloss.Color("#808080"))
)

// ---------------------------------------------------------------------------
// Init
// ---------------------------------------------------------------------------

func initialModel() model {
	configPath, _ := GetConfigPath()
	config, err := LoadConfig()
	status := "Ready"
	if err != nil {
		status = fmt.Sprintf("Error loading config: %v", err)
		config = DefaultAppConfig()
	}
	// Ensure all phases exist
	config.Normalize()

	return model{
		config:     config,
		configPath: configPath,
		cursor:     0,
		fieldCursor: 0,
		focus:      FocusPhases,
		status:     status,
	}
}

func (m model) Init() tea.Cmd {
	return nil
}

// ---------------------------------------------------------------------------
// Update
// ---------------------------------------------------------------------------

func (m model) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.WindowSizeMsg:
		m.width = msg.Width
		m.height = msg.Height
		return m, nil

	case tea.KeyMsg:
		// Info modal has priority
		if m.infoOpen {
			switch msg.String() {
			case "esc", "enter", "i":
				m.infoOpen = false
			}
			return m, nil
		}

		// Model picker has priority over edit
		if m.modelPicker != nil {
			m.handleModelPickerKey(msg)
			return m, nil
		}

		// Edit modal
		if m.editing != nil {
			m.handleEditKey(msg)
			return m, nil
		}

		// Normal mode
		switch msg.String() {
		case "ctrl+c", "q":
			return m, tea.Quit

		case "tab":
			if m.focus == FocusPhases {
				m.focus = FocusFields
			} else {
				m.focus = FocusPhases
			}

		case "up", "k":
			m.moveCursor(-1)

		case "down", "j":
			m.moveCursor(1)

		case "enter":
			m.activateField()

		case "esc":
			if m.focus == FocusFields {
				m.focus = FocusPhases
			}

		case "s":
			m.saveConfig()

		case "a":
			m.applyToOpencode()

		case "A":
			m.copyAll()

		case "r":
			m.resetPhase()

		case "i":
			m.infoOpen = true
		}
	}

	return m, nil
}

func (m *model) moveCursor(delta int) {
	switch m.focus {
	case FocusPhases:
		m.cursor += delta
		if m.cursor < 0 {
			m.cursor = 0
		}
		if m.cursor >= len(SddPhaseKeys) {
			m.cursor = len(SddPhaseKeys) - 1
		}
	case FocusFields:
		m.fieldCursor += delta
		if m.fieldCursor < 0 {
			m.fieldCursor = 0
		}
		if m.fieldCursor >= len(allFields) {
			m.fieldCursor = len(allFields) - 1
		}
	}
}

func (m *model) activateField() {
	if m.focus == FocusPhases {
		m.focus = FocusFields
		return
	}

	key := SddPhaseKeys[m.cursor]
	phase := m.config.Assignment(key)
	field := allFields[m.fieldCursor]

	switch field {
	case FieldEnabled:
		phase.Enabled = !phase.Enabled
		m.config.SetAssignment(key, phase)
		m.dirty = true
		m.status = fmt.Sprintf("%s toggled", field.Label())

	case FieldPrimaryModel:
		m.openModelPicker(field, phase.PrimaryModel)

	case FieldFallbackModel:
		m.openModelPicker(field, phase.FallbackModel)

	case FieldPromptPlaceholder:
		m.startEdit(field, phase.PromptPlaceholder)
	}
}

func (m *model) openModelPicker(field Field, currentValue string) {
	cursor := len(availableModels) - 1 // default to "custom..."
	for i, mod := range availableModels {
		if mod == currentValue {
			cursor = i
			break
		}
	}
	m.modelPicker = &ModelPickerState{Field: field, Cursor: cursor}
	m.status = fmt.Sprintf("Selecting %s", field.Label())
}

func (m *model) handleModelPickerKey(msg tea.KeyMsg) {
	if m.modelPicker == nil {
		return
	}

	switch msg.String() {
	case "up", "k":
		if m.modelPicker.Cursor > 0 {
			m.modelPicker.Cursor--
		}

	case "down", "j":
		if m.modelPicker.Cursor < len(availableModels)-1 {
			m.modelPicker.Cursor++
		}

	case "esc":
		m.modelPicker = nil
		m.status = "Model selection cancelled"

	case "enter":
		field := m.modelPicker.Field
		selected := availableModels[m.modelPicker.Cursor]
		m.modelPicker = nil

		if selected == "custom..." {
			key := SddPhaseKeys[m.cursor]
			phase := m.config.Assignment(key)
			current := ""
			switch field {
			case FieldPrimaryModel:
				current = phase.PrimaryModel
			case FieldFallbackModel:
				current = phase.FallbackModel
			}
			m.startEdit(field, current)
		} else {
			m.setModelValue(field, selected)
			m.status = fmt.Sprintf("%s selected", field.Label())
		}
	}
}

func (m *model) setModelValue(field Field, value string) {
	key := SddPhaseKeys[m.cursor]
	phase := m.config.Assignment(key)
	switch field {
	case FieldPrimaryModel:
		phase.PrimaryModel = value
	case FieldFallbackModel:
		phase.FallbackModel = value
	default:
		return
	}
	m.config.SetAssignment(key, phase)
	m.dirty = true
}

func (m *model) startEdit(field Field, buffer string) {
	m.editing = &EditState{Field: field, Buffer: buffer}
}

func (m *model) handleEditKey(msg tea.KeyMsg) {
	if m.editing == nil {
		return
	}

	switch msg.String() {
	case "esc":
		m.editing = nil
		m.status = "Edit cancelled"

	case "enter":
		m.commitEdit()

	case "backspace":
		if len(m.editing.Buffer) > 0 {
			m.editing.Buffer = m.editing.Buffer[:len(m.editing.Buffer)-1]
		}

	default:
		if len(msg.String()) == 1 {
			m.editing.Buffer += msg.String()
		}
	}
}

func (m *model) commitEdit() {
	if m.editing == nil {
		return
	}

	key := SddPhaseKeys[m.cursor]
	phase := m.config.Assignment(key)

	switch m.editing.Field {
	case FieldPrimaryModel:
		phase.PrimaryModel = m.editing.Buffer
	case FieldFallbackModel:
		phase.FallbackModel = m.editing.Buffer
	case FieldPromptPlaceholder:
		phase.PromptPlaceholder = m.editing.Buffer
	}

	m.config.SetAssignment(key, phase)
	m.dirty = true
	m.status = fmt.Sprintf("%s updated", m.editing.Field.Label())
	m.editing = nil
}

func (m *model) saveConfig() {
	if err := m.config.Save(); err != nil {
		m.status = fmt.Sprintf("Error saving: %v", err)
	} else {
		m.dirty = false
		m.status = fmt.Sprintf("Saved %s", m.configPath)
	}
}

func (m *model) applyToOpencode() {
	summary, err := applyConfig(m.config)
	if err != nil {
		m.status = fmt.Sprintf("Apply error: %v", err)
	} else {
		m.status = summary
		m.lastApplySummary = summary
	}
}

func (m *model) copyAll() {
	key := SddPhaseKeys[m.cursor]
	current := m.config.Assignment(key)
	for _, k := range SddPhaseKeys {
		m.config.SetAssignment(k, current)
	}
	m.dirty = true
	m.status = "Copied current phase config to all phases"
}

func (m *model) resetPhase() {
	key := SddPhaseKeys[m.cursor]
	defaults := DefaultAppConfig()
	m.config.SetAssignment(key, defaults.Phases[key])
	m.dirty = true
	m.status = fmt.Sprintf("Reset %s", key)
}

// ---------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------

func (m model) View() string {
	if m.width == 0 || m.height == 0 {
		return titleStyle.Render("SDD Gemini Phase Terminal (Go)") + "\nLoading..."
	}

	header := m.renderHeader()
	body := m.renderBody()
	footer := m.renderFooter()

	var content string
	if m.infoOpen {
		content = lipgloss.JoinVertical(lipgloss.Left, header, body, m.renderInfoModal(), footer)
	} else if m.modelPicker != nil {
		content = lipgloss.JoinVertical(lipgloss.Left, header, body, m.renderModelPickerModal(), footer)
	} else if m.editing != nil {
		content = lipgloss.JoinVertical(lipgloss.Left, header, body, m.renderEditModal(), footer)
	} else {
		content = lipgloss.JoinVertical(lipgloss.Left, header, body, footer)
	}

	return content
}

func (m model) renderHeader() string {
	dirtyStr := "no"
	if m.dirty {
		dirtyStr = "yes"
	}

	dirtyStyle := greenStyle
	if m.dirty {
		dirtyStyle = lipgloss.NewStyle().Foreground(lipgloss.Color("#FFFF00")).Bold(true)
	}

	lines := []string{
		cyanStyle.Bold(true).Render("╔══════════════════════════════════════╗"),
		cyanStyle.Bold(true).Render("║      SDD GEMINI PHASE TERMINAL       ║"),
		cyanStyle.Bold(true).Render("╚══════════════════════════════════════╝"),
		fmt.Sprintf("%s %s    %s %s",
			blueStyle.Render("config:"), m.configPath,
			blueStyle.Render("dirty:"), dirtyStyle.Render(dirtyStr)),
		fmt.Sprintf("%s %s    %s %s",
			blueStyle.Render("mode:"), magentaStyle.Bold(true).Render("global OpenCode only"),
			blueStyle.Render("flow:"), greenStyle.Bold(true).Render("Gemini -> SDD")),
	}

	content := strings.Join(lines, "\n")
	return headerBorderStyle.BorderForeground(lipgloss.Color("#008888")).
		Width(m.width - 2).
		Render(content)
}

func (m model) renderBody() string {
	phasesList := m.renderPhasesList()
	detail := m.renderDetail()

	// Calculate widths for split
	phaseWidth := m.width * 34 / 100
	if phaseWidth < 20 {
		phaseWidth = 20
	}
	detailWidth := m.width - phaseWidth - 4 // account for borders/padding
	if detailWidth < 30 {
		detailWidth = 30
	}

	phasesList = phaseListBorderStyle.Width(phaseWidth).Render(phasesList)
	detail = detailBorderStyle.Width(detailWidth).Render(detail)

	return lipgloss.JoinHorizontal(lipgloss.Top, phasesList, detail)
}

func (m model) renderPhasesList() string {
	var lines []string
	for i, key := range SddPhaseKeys {
		cursor := " "
		if m.cursor == i {
			cursor = ">"
		}

		phase := m.config.Assignment(key)
		status := statusOffStyle.Render("[off]")
		marker := "◇ "
		if phase.Enabled {
			status = statusOnStyle.Render("[on] ")
			marker = "◆ "
		}

		line := fmt.Sprintf("%s %s%s %s", cursor, marker, status, key)
		if m.cursor == i {
			if m.focus == FocusPhases {
				lines = append(lines, selectedStyle.Render(line))
			} else {
				lines = append(lines, phaseStyle.Render(line))
			}
		} else {
			lines = append(lines, phaseStyle.Render(line))
		}
	}

	return cyanStyle.Render("SDD Phases") + "\n" + strings.Join(lines, "\n")
}

func (m model) renderDetail() string {
	key := SddPhaseKeys[m.cursor]
	meta := PhaseMetadata[key]
	phase := m.config.Assignment(key)

	var lines []string
	lines = append(lines, cyanStyle.Bold(true).Render(meta.Title))
	lines = append(lines, fmt.Sprintf("%s %s", blueStyle.Render("skill key:"), meta.Key))
	lines = append(lines, fmt.Sprintf("%s %s", blueStyle.Render("output:"), meta.OutputLabel))
	lines = append(lines, "")

	for i, field := range allFields {
		selected := m.focus == FocusFields && m.fieldCursor == i
		prefix := " "
		if selected {
			prefix = ">"
		}

		labelStyle := highlightStyle
		if !selected {
			labelStyle = phaseStyle
		}

		var value string
		var valueStyle lipgloss.Style
		switch field {
		case FieldEnabled:
			if phase.Enabled {
				value = "on"
				valueStyle = statusOnStyle
			} else {
				value = "off"
				valueStyle = statusOffStyle
			}
		case FieldPrimaryModel:
			value = phase.PrimaryModel
			valueStyle = grayStyle
		case FieldFallbackModel:
			value = phase.FallbackModel
			valueStyle = grayStyle
		case FieldPromptPlaceholder:
			value = phase.PromptPlaceholder
			valueStyle = grayStyle
		}

		lines = append(lines, fmt.Sprintf("%s %s: %s",
			prefix, labelStyle.Render(field.Label()), valueStyle.Render(value)))
	}

	lines = append(lines, "")
	lines = append(lines, magentaStyle.Bold(true).Render("Apply behavior:"))
	lines = append(lines, fmt.Sprintf("%s %s",
		blueStyle.Render("- primary:"),
		fmt.Sprintf("gemini -m %s -p \"%s\"", phase.PrimaryModel, phase.PromptPlaceholder)))
	lines = append(lines, fmt.Sprintf("%s %s",
		blueStyle.Render("- fallback:"),
		fmt.Sprintf("gemini -m %s -p \"%s\"", phase.FallbackModel, phase.PromptPlaceholder)))
	lines = append(lines, fmt.Sprintf("%s %s",
		blueStyle.Render("- transport:"), greenStyle.Render("complete prompt via stdin")))
	lines = append(lines, fmt.Sprintf("%s %s",
		blueStyle.Render("- target roots:"), magentaStyle.Bold(true).Render("global only")))

	modeStr := "Plain SDD"
	modeStyle := grayStyle
	if phase.Enabled {
		modeStr = "Gemini first -> SDD fallback"
		modeStyle = greenStyle.Bold(true)
	}
	lines = append(lines, fmt.Sprintf("%s %s",
		blueStyle.Render("- phase mode:"), modeStyle.Render(modeStr)))

	if m.lastApplySummary != "" {
		lines = append(lines, "")
		lines = append(lines, magentaStyle.Bold(true).Render("Last apply summary:"))
		lines = append(lines, m.lastApplySummary)
	}

	return cyanStyle.Render("Phase Detail") + "\n" + strings.Join(lines, "\n")
}

func (m model) renderFooter() string {
	helpLines := []string{
		fmt.Sprintf("%s    %s",
			yellowStyle().Render("[↑↓] move   [tab] focus   [enter] select   [esc] cancel   [i] info"),
			greenStyle.Bold(true).Render("[s] save   [a] apply   [A] copy-all   [r] reset   [q] quit")),
		fmt.Sprintf("%s %s",
			blueStyle.Render("status »"), statusStyle(m.status)),
	}

	content := strings.Join(helpLines, "\n")
	return footerBorderStyle.Width(m.width - 2).Render(content)
}

func yellowStyle() lipgloss.Style {
	return lipgloss.NewStyle().Foreground(lipgloss.Color("#FFFF00"))
}

func statusStyle(status string) lipgloss.Style {
	lower := strings.ToLower(status)
	if strings.Contains(lower, "applied") || strings.Contains(lower, "saved") || strings.Contains(lower, "updated") {
		return greenStyle.Bold(true)
	}
	if strings.Contains(lower, "cancel") || strings.Contains(lower, "reset") {
		return lipgloss.NewStyle().Foreground(lipgloss.Color("#FFFF00")).Bold(true)
	}
	if strings.Contains(lower, "error") || strings.Contains(lower, "failed") {
		return lipgloss.NewStyle().Foreground(lipgloss.Color("#FF0000")).Bold(true)
	}
	return cyanStyle
}

func (m model) renderEditModal() string {
	if m.editing == nil {
		return ""
	}

	lines := []string{
		highlightStyle.Bold(true).Render(fmt.Sprintf("Editing %s", m.editing.Field.Label())),
		"",
		phaseStyle.Render(m.editing.Buffer),
		"",
		fmt.Sprintf("%s save  %s cancel",
			greenStyle.Bold(true).Render("Enter"),
			lipgloss.NewStyle().Foreground(lipgloss.Color("#FF0000")).Bold(true).Render("Esc")),
	}

	content := strings.Join(lines, "\n")
	return modalBorderStyle.Render(content)
}

func (m model) renderModelPickerModal() string {
	if m.modelPicker == nil {
		return ""
	}

	var lines []string
	for i, mod := range availableModels {
		cursor := " "
		if m.modelPicker.Cursor == i {
			cursor = ">"
		}
		line := fmt.Sprintf("%s %s", cursor, mod)
		if m.modelPicker.Cursor == i {
			lines = append(lines, selectedStyle.Render(line))
		} else {
			lines = append(lines, phaseStyle.Render(line))
		}
	}

	title := fmt.Sprintf("Select %s", m.modelPicker.Field.Label())
	content := cyanStyle.Render(title) + "\n" + strings.Join(lines, "\n")
	return modalBorderStyle.Render(content)
}

func (m model) renderInfoModal() string {
	lines := []string{
		cyanStyle.Bold(true).Render("TUI Component Descriptions & Behavior"),
		"",
		highlightStyle.Bold(true).Render("Header:"),
		"  - config: Absolute path to the .opencode JSON file being edited.",
		"  - dirty: Indicates if there are unsaved changes in memory.",
		"  - flow: SDD Gemini Phase terminal implements a 'Gemini -> SDD' orchestration.",
		"",
		highlightStyle.Bold(true).Render("Actionable Fields (Phase Detail):"),
		"  - Enabled: If 'on', this phase will use Gemini AI for its logic execution.",
		"  - Primary Model: The LLM model used for the first attempt of the phase.",
		"  - Fallback Model: The LLM model used if the primary model fails or times out.",
		"  - Prompt arg: The specific argument passed to the 'gemini' CLI tool.",
		"",
		highlightStyle.Bold(true).Render("Understanding 'Apply Behavior':"),
		"  - primary/fallback: Represents the exact shell command that will be generated.",
		"  - transport: Information is passed via stdin to ensure no character escaping issues.",
		"  - phase mode: 'Gemini first' means it attempts AI synthesis, then uses SDD as guard.",
		"               'Plain SDD' means the phase remains manual or non-AI assisted.",
		"",
		highlightStyle.Bold(true).Render("Command Bar & Global Actions:"),
		"  [a] Apply: Synchronizes the current TUI state with the AGENTS.md file in the project.",
		"  [s] Save: Persists the current configuration to the .opencode file on disk.",
		"  [A] Copy-All: Takes the current selected phase config and applies it to every other phase.",
		"  [r] Reset: Restores the selected phase to its factory default configuration.",
		"",
		grayStyle.Render("Press [Esc], [Enter], or [i] to close this panel."),
	}

	content := strings.Join(lines, "\n")
	return infoBorderStyle.Render(content)
}

// ---------------------------------------------------------------------------
// Apply to OpenCode (Go equivalent of Rust's apply_config)
// ---------------------------------------------------------------------------

func applyConfig(config *AppConfig) (string, error) {
	homeDir, err := os.UserHomeDir()
	if err != nil {
		return "", fmt.Errorf("cannot determine home directory: %w", err)
	}

	agentsPath := filepath.Join(homeDir, ".config", "opencode", "AGENTS.md")
	block := renderAgentsBlock(config)

	existing, err := os.ReadFile(agentsPath)
	if err != nil {
		// If file doesn't exist, create it with just the block
		if os.IsNotExist(err) {
			return fmt.Sprintf("Created %s with Gemini routing block", agentsPath), os.WriteFile(agentsPath, []byte(block), 0644)
		}
		return "", fmt.Errorf("cannot read AGENTS.md: %w", err)
	}

	updated := replaceOrAppendBlock(string(existing), block)
	if err := os.WriteFile(agentsPath, []byte(updated), 0644); err != nil {
		return "", fmt.Errorf("cannot write AGENTS.md: %w", err)
	}

	enabled := []string{}
	for _, key := range SddPhaseKeys {
		if config.Assignment(key).Enabled {
			enabled = append(enabled, key)
		}
	}
	enabledStr := "none"
	if len(enabled) > 0 {
		enabledStr = strings.Join(enabled, ", ")
	}

	return fmt.Sprintf("Applied to %s | enabled phases: %s", agentsPath, enabledStr), nil
}

func renderAgentsBlock(config *AppConfig) string {
	var lines []string
	lines = append(lines, agentsStart)
	lines = append(lines, "## Managed SDD Gemini Routing")
	lines = append(lines, "")
	lines = append(lines, "This block is managed by `sdd-gemini-phase-terminal`.")
	lines = append(lines, "Enabled phases are Gemini-managed: they run Gemini first and fall back to normal SDD if Gemini fails.")
	lines = append(lines, "Disabled phases remain plain SDD with no Gemini injection.")
	lines = append(lines, "Configured phases keep the original SDD contract, persistence rules, execution order, and return format.")
	lines = append(lines, "Gemini is injected only as Step 0 draft generation via direct terminal CLI using shell-safe stdin handoff for the COMPLETE launch prompt.")
	lines = append(lines, "Do not interpolate the full launch prompt directly into the shell command.")
	lines = append(lines, "")

	enabled := []string{}
	for _, key := range SddPhaseKeys {
		phase := config.Assignment(key)
		if phase.Enabled {
			enabled = append(enabled, key)
		}
	}

	if len(enabled) == 0 {
		lines = append(lines, "- No SDD phases are currently Gemini-managed.")
	} else {
		lines = append(lines, "- Enabled phases:")
		for _, key := range enabled {
			phase := config.Assignment(key)
			lines = append(lines, fmt.Sprintf("  - `%s` -> primary `%s` -> fallback `%s`",
				key, phase.PrimaryModel, phase.FallbackModel))
		}
	}

	lines = append(lines, "")
	lines = append(lines, agentsEnd)
	return strings.Join(lines, "\n")
}

func replaceOrAppendBlock(existing, block string) string {
	startIdx := strings.Index(existing, agentsStart)
	endIdx := strings.Index(existing, agentsEnd)

	if startIdx != -1 && endIdx != -1 && endIdx > startIdx {
		// Replace existing block (include the end marker)
		endIdx += len(agentsEnd)
		return existing[:startIdx] + block + existing[endIdx:]
	}

	// Append
	if !strings.HasSuffix(existing, "\n") {
		existing += "\n"
	}
	return existing + "\n" + block + "\n"
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

func main() {
	p := tea.NewProgram(initialModel(), tea.WithAltScreen())
	if _, err := p.Run(); err != nil {
		fmt.Fprintf(os.Stderr, "Alas, there's been an error: %v\n", err)
		os.Exit(1)
	}
}
