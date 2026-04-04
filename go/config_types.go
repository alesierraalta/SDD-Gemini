package main

// PhaseAssignment matches Rust's PhaseAssignment struct
type PhaseAssignment struct {
	Enabled           bool   `toml:"enabled"`
	PrimaryModel      string `toml:"primary_model"`
	FallbackModel     string `toml:"fallback_model"`
	PromptPlaceholder string `toml:"prompt_placeholder"`
	UseStdinHandoff   bool   `toml:"use_stdin_handoff"`
}

// AppConfig matches Rust's AppConfig struct
type AppConfig struct {
	Phases map[string]PhaseAssignment `toml:"phases"`
}

// SddPhaseKeys matches the keys defined in Rust's phases.rs
var SddPhaseKeys = []string{
	"sdd-init",
	"sdd-explore",
	"sdd-propose",
	"sdd-spec",
	"sdd-design",
	"sdd-tasks",
	"sdd-apply",
	"sdd-verify",
	"sdd-archive",
}

// PhaseMeta holds metadata for an SDD phase.
type PhaseMeta struct {
	Key        string
	Title      string
	OutputLabel string
}

// PhaseMetadata returns metadata for all SDD phases, matching Rust's phases.rs.
var PhaseMetadata = map[string]PhaseMeta{
	"sdd-init":     {Key: "sdd-init", Title: "Initialize", OutputLabel: "initialization output"},
	"sdd-explore":  {Key: "sdd-explore", Title: "Explore", OutputLabel: "exploration output"},
	"sdd-propose":  {Key: "sdd-propose", Title: "Propose", OutputLabel: "proposal output"},
	"sdd-spec":     {Key: "sdd-spec", Title: "Spec", OutputLabel: "specification output"},
	"sdd-design":   {Key: "sdd-design", Title: "Design", OutputLabel: "design output"},
	"sdd-tasks":    {Key: "sdd-tasks", Title: "Tasks", OutputLabel: "task breakdown output"},
	"sdd-apply":    {Key: "sdd-apply", Title: "Apply", OutputLabel: "implementation output"},
	"sdd-verify":   {Key: "sdd-verify", Title: "Verify", OutputLabel: "verification report"},
	"sdd-archive":  {Key: "sdd-archive", Title: "Archive", OutputLabel: "archive output"},
}

// DefaultPhaseAssignment returns the default assignment for a phase,
// matching Rust's default_assignment_for (sdd-explore and sdd-verify enabled by default).
func DefaultPhaseAssignment(key string) PhaseAssignment {
	enabled := key == "sdd-explore" || key == "sdd-verify"
	return PhaseAssignment{
		Enabled:           enabled,
		PrimaryModel:      "gemini-3.1-pro-preview",
		FallbackModel:     "gemini-3-flash-preview",
		PromptPlaceholder: " ",
		UseStdinHandoff:   true,
	}
}

// DefaultAppConfig returns a fully populated AppConfig with all phases initialized
// to their default values, matching Rust's AppConfig::default().
func DefaultAppConfig() *AppConfig {
	phases := make(map[string]PhaseAssignment)
	for _, key := range SddPhaseKeys {
		phases[key] = DefaultPhaseAssignment(key)
	}
	return &AppConfig{Phases: phases}
}

// Normalize ensures all known phase keys exist in the config map.
func (c *AppConfig) Normalize() {
	for _, key := range SddPhaseKeys {
		if _, ok := c.Phases[key]; !ok {
			c.Phases[key] = DefaultPhaseAssignment(key)
		}
	}
}

// Assignment returns the PhaseAssignment for the given key, or the default if missing.
func (c *AppConfig) Assignment(key string) PhaseAssignment {
	if pa, ok := c.Phases[key]; ok {
		return pa
	}
	return DefaultPhaseAssignment(key)
}

// SetAssignment sets the PhaseAssignment for the given key.
func (c *AppConfig) SetAssignment(key string, pa PhaseAssignment) {
	c.Phases[key] = pa
}
