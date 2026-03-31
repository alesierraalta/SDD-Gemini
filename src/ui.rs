use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::prelude::{Color, Modifier, Span, Style};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Terminal;

use crate::config::{AppConfig, ConfigStore};
use crate::opencode::{apply_config, ApplySummary, OpencodePaths};
use crate::phases::SddPhase;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    Phases,
    Fields,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Enabled,
    PrimaryModel,
    FallbackModel,
    PromptPlaceholder,
}

impl Field {
    const ALL: [Field; 4] = [
        Field::Enabled,
        Field::PrimaryModel,
        Field::FallbackModel,
        Field::PromptPlaceholder,
    ];

    fn label(self) -> &'static str {
        match self {
            Field::Enabled => "Enabled",
            Field::PrimaryModel => "Primary model",
            Field::FallbackModel => "Fallback model",
            Field::PromptPlaceholder => "Prompt arg",
        }
    }
}

const AVAILABLE_MODELS: [&str; 10] = [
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
];

#[derive(Debug, Clone)]
struct EditState {
    field: Field,
    buffer: String,
}

#[derive(Debug, Clone)]
struct ModelPickerState {
    field: Field,
    cursor: usize,
}

#[derive(Debug, Clone)]
pub struct App {
    config_store: ConfigStore,
    opencode_paths: OpencodePaths,
    config: AppConfig,
    phase_cursor: usize,
    field_cursor: usize,
    focus: Focus,
    editing: Option<EditState>,
    model_picker: Option<ModelPickerState>,
    status: String,
    last_apply_summary: Option<Vec<String>>,
    dirty: bool,
    info_open: bool,
}

impl App {
    pub fn new(
        config_store: ConfigStore,
        opencode_paths: OpencodePaths,
        config: AppConfig,
    ) -> Self {
        Self {
            config_store,
            opencode_paths,
            config,
            phase_cursor: 0,
            field_cursor: 0,
            focus: Focus::Phases,
            editing: None,
            model_picker: None,
            status: "Ready".to_string(),
            last_apply_summary: None,
            dirty: false,
            info_open: false,
        }
    }

    pub fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        let result = self.event_loop(&mut terminal);

        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;

        result
    }

    fn event_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        loop {
            terminal.draw(|frame| self.draw(frame))?;
            if event::poll(Duration::from_millis(200))? {
                if let Event::Key(key) = event::read()? {
                    if !should_process_key_event(&key) {
                        continue;
                    }
                    if self.handle_key(key)? {
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut ratatui::Frame) {
        let chunks = Layout::vertical([
            Constraint::Length(6),
            Constraint::Min(0),
            Constraint::Length(4),
        ])
        .split(frame.area());

        self.draw_header(frame, chunks[0]);
        self.draw_body(frame, chunks[1]);
        self.draw_footer(frame, chunks[2]);

        if self.info_open {
            self.draw_info(frame);
        } else if let Some(picker) = &self.model_picker {
            self.draw_model_picker(frame, picker);
        } else if let Some(editing) = &self.editing {
            self.draw_modal(frame, editing);
        }
    }

    fn draw_info(&self, frame: &mut ratatui::Frame) {
        let area = centered_rect(85, 85, frame.area());
        frame.render_widget(Clear, area);

        let lines = vec![
            Line::from(Span::styled(
                "TUI Component Descriptions & Behavior",
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled("Header:", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
            Line::from("  - config: Absolute path to the .opencode JSON file being edited."),
            Line::from("  - dirty: Indicates if there are unsaved changes in memory."),
            Line::from("  - flow: SDD Gemini Phase terminal implements a 'Gemini -> SDD' orchestration."),
            Line::from(""),
            Line::from(Span::styled("Actionable Fields (Phase Detail):", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
            Line::from("  - Enabled: If 'on', this phase will use Gemini AI for its logic execution."),
            Line::from("  - Primary Model: The LLM model used for the first attempt of the phase."),
            Line::from("  - Fallback Model: The LLM model used if the primary model fails or times out."),
            Line::from("  - Prompt arg: The specific argument passed to the 'gemini' CLI tool."),
            Line::from(""),
            Line::from(Span::styled("Understanding 'Apply Behavior':", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
            Line::from("  - primary/fallback: Represents the exact shell command that will be generated."),
            Line::from("  - transport: Information is passed via stdin to ensure no character escaping issues."),
            Line::from("  - phase mode: 'Gemini first' means it attempts AI synthesis, then uses SDD as guard."),
            Line::from("               'Plain SDD' means the phase remains manual or non-AI assisted."),
            Line::from(""),
            Line::from(Span::styled("Command Bar & Global Actions:", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
            Line::from("  [a] Apply: Synchronizes the current TUI state with the AGENTS.md file in the project."),
            Line::from("  [s] Save: Persists the current configuration to the .opencode file on disk."),
            Line::from("  [A] Copy-All: Takes the current selected phase config and applies it to every other phase."),
            Line::from("  [r] Reset: Restores the selected phase to its factory default configuration."),
            Line::from(""),
            Line::from(Span::styled("Press [Esc], [Enter], or [i] to close this panel.", Style::default().fg(Color::Gray))),
        ];

        let widget = Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Yellow))
                    .title(Span::styled("Help / Info", Style::default().fg(Color::Cyan))),
            );
        frame.render_widget(widget, area);
    }

    fn draw_header(&self, frame: &mut ratatui::Frame, area: Rect) {
        let title = Paragraph::new(vec![
            Line::from(Span::styled(
                "╔══════════════════════════════════════╗",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(Span::styled(
                "║      SDD GEMINI PHASE TERMINAL       ║",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                "╚══════════════════════════════════════╝",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(vec![
                Span::styled("config: ", Style::default().fg(Color::Blue)),
                Span::raw(self.config_store.path().display().to_string()),
                Span::raw("    "),
                Span::styled("dirty: ", Style::default().fg(Color::Blue)),
                Span::styled(
                    if self.dirty { "yes" } else { "no" },
                    if self.dirty {
                        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(Color::Green)
                    },
                ),
            ]),
            Line::from(vec![
                Span::styled("mode: ", Style::default().fg(Color::Blue)),
                Span::styled(
                    "global OpenCode only",
                    Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
                ),
                Span::raw("    "),
                Span::styled("flow: ", Style::default().fg(Color::Blue)),
                Span::styled("Gemini -> SDD", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            ]),
        ])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(Span::styled("┤ Overview ├", Style::default().fg(Color::Cyan))),
        );
        frame.render_widget(title, area);
    }

    fn draw_body(&self, frame: &mut ratatui::Frame, area: Rect) {
        let chunks = Layout::horizontal([Constraint::Percentage(34), Constraint::Percentage(66)])
            .split(area);
        self.draw_phases(frame, chunks[0]);
        self.draw_detail(frame, chunks[1]);
    }

    fn draw_phases(&self, frame: &mut ratatui::Frame, area: Rect) {
        let items: Vec<ListItem> = SddPhase::ALL
            .into_iter()
            .map(|phase| {
                let assignment = self.config.assignment(phase);
                let marker_style = if assignment.enabled {
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
                };
                ListItem::new(Line::from(vec![
                    Span::styled(
                        if assignment.enabled { "◆ " } else { "◇ " },
                        marker_style,
                    ),
                    Span::styled(
                        if assignment.enabled { "[on] " } else { "[off] " },
                        marker_style,
                    ),
                    Span::styled(phase.meta().key, Style::default().fg(Color::White)),
                ]))
            })
            .collect();

        let mut state = ListState::default();
        state.select(Some(self.phase_cursor));

        let widget = List::new(items)
            .highlight_style(
                Style::default()
                    .fg(if self.focus == Focus::Phases {
                        Color::Yellow
                    } else {
                        Color::Gray
                    })
                    .bg(if self.focus == Focus::Phases {
                        Color::DarkGray
                    } else {
                        Color::Reset
                    })
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(if self.focus == Focus::Phases {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default().fg(Color::DarkGray)
                    })
                    .title(Span::styled("SDD Phases", Style::default().fg(Color::Cyan))),
            );
        frame.render_stateful_widget(widget, area, &mut state);
    }

    fn draw_detail(&self, frame: &mut ratatui::Frame, area: Rect) {
        let phase = self.selected_phase();
        let assignment = self.config.assignment(phase);
        let fields = vec![
            (Field::Enabled, if assignment.enabled { "on".to_string() } else { "off".to_string() }),
            (Field::PrimaryModel, assignment.primary_model),
            (Field::FallbackModel, assignment.fallback_model),
            (Field::PromptPlaceholder, assignment.prompt_placeholder),
        ];

        let mut lines = vec![
            Line::from(Span::styled(
                phase.meta().title,
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            )),
            Line::from(vec![
                Span::styled("skill key: ", Style::default().fg(Color::Blue)),
                Span::raw(phase.meta().key),
            ]),
            Line::from(vec![
                Span::styled("output: ", Style::default().fg(Color::Blue)),
                Span::raw(phase.meta().output_label),
            ]),
            Line::from(""),
        ];

        for (index, (field, value)) in fields.into_iter().enumerate() {
            let selected = self.focus == Focus::Fields && self.field_cursor == index;
            let prefix = if selected { ">" } else { " " };
            let label_style = if selected {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            let value_style = if field == Field::Enabled {
                if value == "on" {
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
                }
            } else {
                Style::default().fg(Color::Gray)
            };
            lines.push(Line::from(vec![
                Span::styled(format!("{} {}: ", prefix, field.label()), label_style),
                Span::styled(value, value_style),
            ]));
        }

        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Apply behavior:",
            Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(vec![
            Span::styled("- primary: ", Style::default().fg(Color::Blue)),
            Span::raw(format!(
                "gemini -m {} -p \"{}\"",
                self.config.assignment(phase).primary_model,
                self.config.assignment(phase).prompt_placeholder
            )),
        ]));
        lines.push(Line::from(vec![
            Span::styled("- fallback: ", Style::default().fg(Color::Blue)),
            Span::raw(format!(
                "gemini -m {} -p \"{}\"",
                self.config.assignment(phase).fallback_model,
                self.config.assignment(phase).prompt_placeholder
            )),
        ]));
        lines.push(Line::from(vec![
            Span::styled("- transport: ", Style::default().fg(Color::Blue)),
            Span::styled("complete prompt via stdin", Style::default().fg(Color::Green)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("- target roots: ", Style::default().fg(Color::Blue)),
            Span::styled("global only", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("- phase mode: ", Style::default().fg(Color::Blue)),
            Span::styled(
                if self.config.assignment(phase).enabled {
                    "Gemini first -> SDD fallback"
                } else {
                    "Plain SDD"
                },
                if self.config.assignment(phase).enabled {
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Gray)
                },
            ),
        ]));

        if let Some(summary) = &self.last_apply_summary {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "Last apply summary:",
                Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
            )));
            for item in summary {
                lines.push(Line::from(Span::styled(item.as_str(), Style::default().fg(Color::White))));
            }
        }

        let widget = Paragraph::new(Text::from(lines))
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(if self.focus == Focus::Fields {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default().fg(Color::DarkGray)
                    })
                    .title(Span::styled("Phase Detail", Style::default().fg(Color::Cyan))),
            );
        frame.render_widget(widget, area);
    }

    fn draw_footer(&self, frame: &mut ratatui::Frame, area: Rect) {
        let help = vec![
            Line::from(Span::styled(
                "[↑↓] move   [tab] focus   [enter] select   [esc] cancel   [i] info",
                Style::default().fg(Color::Yellow),
            )),
            Line::from(Span::styled(
                "[s] save   [a] apply   [A] copy-all   [r] reset   [q] quit",
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
            )),
            Line::from(vec![
                Span::styled("status » ", Style::default().fg(Color::Blue)),
                Span::styled(self.status.as_str(), status_style(&self.status)),
            ]),
        ];
        let widget = Paragraph::new(help).block(
            Block::default()
                .borders(Borders::ALL)
                .title(Span::styled("┤ Command Bar ├", Style::default().fg(Color::Cyan))),
        );
        frame.render_widget(widget, area);
    }

    fn draw_modal(&self, frame: &mut ratatui::Frame, editing: &EditState) {
        let area = centered_rect(60, 20, frame.area());
        frame.render_widget(Clear, area);
        let content = Paragraph::new(vec![
            Line::from(Span::styled(
                format!("Editing {}", editing.field.label()),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(editing.buffer.as_str(), Style::default().fg(Color::White))),
            Line::from(""),
            Line::from(vec![
                Span::styled("Enter", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                Span::raw(" save  "),
                Span::styled("Esc", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
                Span::raw(" cancel"),
            ]),
        ])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow))
                .title(Span::styled("Edit Field", Style::default().fg(Color::Cyan))),
        );
        frame.render_widget(content, area);
    }

    fn draw_model_picker(&self, frame: &mut ratatui::Frame, picker: &ModelPickerState) {
        let area = centered_rect(60, 45, frame.area());
        frame.render_widget(Clear, area);

        let items: Vec<ListItem> = AVAILABLE_MODELS
            .iter()
            .map(|model| ListItem::new(*model))
            .collect();
        let mut state = ListState::default();
        state.select(Some(picker.cursor));

        let title = format!("Select {}", picker.field.label());
        let list = List::new(items)
            .highlight_style(
                Style::default()
                    .fg(Color::Yellow)
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Yellow))
                    .title(Span::styled(title, Style::default().fg(Color::Cyan))),
            );
        frame.render_stateful_widget(list, area, &mut state);
    }

    fn handle_key(&mut self, key: KeyEvent) -> Result<bool, Box<dyn std::error::Error>> {
        if self.info_open {
            match key.code {
                KeyCode::Esc | KeyCode::Char('i') | KeyCode::Enter => {
                    self.info_open = false;
                }
                _ => {}
            }
            return Ok(false);
        }

        if self.model_picker.is_some() {
            self.handle_model_picker_key(key);
            return Ok(false);
        }

        if self.editing.is_some() {
            self.handle_edit_key(key);
            return Ok(false);
        }

        match key.code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Tab => {
                self.focus = if self.focus == Focus::Phases {
                    Focus::Fields
                } else {
                    Focus::Phases
                }
            }
            KeyCode::Up => self.move_cursor(-1),
            KeyCode::Down => self.move_cursor(1),
            KeyCode::Enter => self.activate_field(),
            KeyCode::Char('s') => self.save_config()?,
            KeyCode::Char('a') => self.apply_to_opencode()?,
            KeyCode::Char('A') => self.copy_current_phase_to_all(),
            KeyCode::Char('r') => self.reset_current_phase(),
            KeyCode::Char('i') => self.info_open = true,
            _ => {}
        }

        Ok(false)
    }

    fn handle_edit_key(&mut self, key: KeyEvent) {
        let mut close = false;
        let mut save = false;

        if let Some(editing) = &mut self.editing {
            match key.code {
                KeyCode::Esc => close = true,
                KeyCode::Enter => {
                    close = true;
                    save = true;
                }
                KeyCode::Backspace => {
                    editing.buffer.pop();
                }
                KeyCode::Char(ch) => editing.buffer.push(ch),
                _ => {}
            }
        }

        if close {
            if save {
                self.commit_edit();
            } else {
                self.status = "Edit cancelled".to_string();
                self.editing = None;
            }
        }
    }

    fn handle_model_picker_key(&mut self, key: KeyEvent) {
        let Some(picker) = &mut self.model_picker else {
            return;
        };

        match key.code {
            KeyCode::Up => {
                picker.cursor = move_index(picker.cursor, AVAILABLE_MODELS.len(), -1);
            }
            KeyCode::Down => {
                picker.cursor = move_index(picker.cursor, AVAILABLE_MODELS.len(), 1);
            }
            KeyCode::Esc => {
                self.model_picker = None;
                self.status = "Model selection cancelled".to_string();
            }
            KeyCode::Enter => {
                let field = picker.field;
                let selected = AVAILABLE_MODELS[picker.cursor];
                self.model_picker = None;
                if selected == "custom..." {
                    let phase = self.selected_phase();
                    let assignment = self.config.assignment(phase);
                    let current = match field {
                        Field::PrimaryModel => assignment.primary_model,
                        Field::FallbackModel => assignment.fallback_model,
                        _ => String::new(),
                    };
                    self.start_edit(field, current);
                } else {
                    self.set_model_value(field, selected.to_string());
                    self.status = format!("{} selected", field.label());
                }
            }
            _ => {}
        }
    }

    fn move_cursor(&mut self, delta: isize) {
        match self.focus {
            Focus::Phases => {
                self.phase_cursor = move_index(self.phase_cursor, SddPhase::ALL.len(), delta);
            }
            Focus::Fields => {
                self.field_cursor = move_index(self.field_cursor, Field::ALL.len(), delta);
            }
        }
    }

    fn activate_field(&mut self) {
        if self.focus == Focus::Phases {
            self.focus = Focus::Fields;
            return;
        }

        let phase = self.selected_phase();
        let mut assignment = self.config.assignment(phase);
        let field = Field::ALL[self.field_cursor];

        match field {
            Field::Enabled => {
                assignment.enabled = !assignment.enabled;
                self.config.set_assignment(phase, assignment);
                self.dirty = true;
                self.status = format!("{} toggled", field.label());
            }
            Field::PrimaryModel => self.open_model_picker(field, &assignment.primary_model),
            Field::FallbackModel => self.open_model_picker(field, &assignment.fallback_model),
            Field::PromptPlaceholder => self.start_edit(field, assignment.prompt_placeholder),
        }
    }

    fn start_edit(&mut self, field: Field, buffer: String) {
        self.editing = Some(EditState { field, buffer });
    }

    fn open_model_picker(&mut self, field: Field, current_value: &str) {
        let cursor = AVAILABLE_MODELS
            .iter()
            .position(|model| *model == current_value)
            .unwrap_or(AVAILABLE_MODELS.len().saturating_sub(1));
        self.model_picker = Some(ModelPickerState { field, cursor });
        self.status = format!("Selecting {}", field.label());
    }

    fn set_model_value(&mut self, field: Field, value: String) {
        let phase = self.selected_phase();
        let mut assignment = self.config.assignment(phase);
        match field {
            Field::PrimaryModel => assignment.primary_model = value,
            Field::FallbackModel => assignment.fallback_model = value,
            _ => return,
        }
        self.config.set_assignment(phase, assignment);
        self.dirty = true;
    }

    fn commit_edit(&mut self) {
        let Some(editing) = self.editing.take() else {
            return;
        };

        let phase = self.selected_phase();
        let mut assignment = self.config.assignment(phase);
        match editing.field {
            Field::Enabled => {}
            Field::PrimaryModel => assignment.primary_model = editing.buffer,
            Field::FallbackModel => assignment.fallback_model = editing.buffer,
            Field::PromptPlaceholder => assignment.prompt_placeholder = editing.buffer,
        }

        self.config.set_assignment(phase, assignment);
        self.dirty = true;
        self.status = format!("{} updated", editing.field.label());
    }

    fn save_config(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.config_store.save(&self.config)?;
        self.dirty = false;
        self.status = format!("Saved {}", self.config_store.path().display());
        Ok(())
    }

    fn apply_to_opencode(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let summary = apply_config(&self.opencode_paths, &self.config)?;
        self.status = render_apply_status(&summary);
        self.last_apply_summary = Some(build_sdd_apply_summary(&summary, &self.config));
        Ok(())
    }

    fn copy_current_phase_to_all(&mut self) {
        let current = self.config.assignment(self.selected_phase());
        for phase in SddPhase::ALL {
            self.config.set_assignment(phase, current.clone());
        }
        self.dirty = true;
        self.status = "Copied current phase config to all phases".to_string();
    }

    fn reset_current_phase(&mut self) {
        let phase = self.selected_phase();
        let default = crate::config::AppConfig::default().assignment(phase);
        self.config.set_assignment(phase, default);
        self.dirty = true;
        self.status = format!("Reset {}", phase.meta().key);
    }

    fn selected_phase(&self) -> SddPhase {
        SddPhase::ALL[self.phase_cursor]
    }
}

fn render_apply_status(summary: &ApplySummary) -> String {
    format!(
        "Applied to {} | skills updated:{} removed:{}",
        summary.agents_path.display(),
        summary.updated_skills.len(),
        summary.removed_blocks.len()
    )
}

fn build_sdd_apply_summary(summary: &ApplySummary, config: &AppConfig) -> Vec<String> {
    let enabled_phases: Vec<&'static str> = SddPhase::ALL
        .into_iter()
        .filter(|phase| config.assignment(*phase).enabled)
        .map(|phase| phase.meta().key)
        .collect();

    vec![
        format!("status: applied"),
        format!("target: {}", summary.agents_path.display()),
        format!("enabled phases: {}", if enabled_phases.is_empty() { "none".to_string() } else { enabled_phases.join(", ") }),
        format!("skills updated: {}", summary.updated_skills.len()),
        format!("skills cleaned: {}", summary.removed_blocks.len()),
    ]
}

fn move_index(current: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    let next = current as isize + delta;
    next.clamp(0, len.saturating_sub(1) as isize) as usize
}

fn should_process_key_event(key: &KeyEvent) -> bool {
    matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat)
}

fn status_style(status: &str) -> Style {
    let lower = status.to_ascii_lowercase();
    if lower.contains("applied") || lower.contains("saved") || lower.contains("updated") {
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
    } else if lower.contains("cancel") || lower.contains("reset") {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else if lower.contains("error") || lower.contains("failed") {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Cyan)
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(area);

    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(popup_layout[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEventState, KeyModifiers};
    use std::path::PathBuf;

    fn test_app() -> App {
        App::new(
            ConfigStore::try_default().unwrap(),
            OpencodePaths {
                agents_path: PathBuf::from("AGENTS.md"),
                config_skills_root: PathBuf::from("config-skills"),
                mirror_skills_root: PathBuf::from("mirror-skills"),
            },
            AppConfig::default(),
        )
    }

    fn key(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind,
            state: KeyEventState::NONE,
        }
    }

    #[test]
    fn filters_release_events() {
        assert!(should_process_key_event(&key(KeyCode::Tab, KeyEventKind::Press)));
        assert!(should_process_key_event(&key(KeyCode::Down, KeyEventKind::Repeat)));
        assert!(!should_process_key_event(&key(KeyCode::Tab, KeyEventKind::Release)));
    }

    #[test]
    fn tab_changes_focus_once_when_release_is_ignored() {
        let mut app = test_app();
        assert_eq!(app.focus, Focus::Phases);

        let press = key(KeyCode::Tab, KeyEventKind::Press);
        if should_process_key_event(&press) {
            let quit = app.handle_key(press).unwrap();
            assert!(!quit);
        }

        let release = key(KeyCode::Tab, KeyEventKind::Release);
        if should_process_key_event(&release) {
            let _ = app.handle_key(release).unwrap();
        }

        assert_eq!(app.focus, Focus::Fields);
    }

    #[test]
    fn down_moves_single_step_when_release_is_ignored() {
        let mut app = test_app();
        assert_eq!(app.phase_cursor, 0);

        let press = key(KeyCode::Down, KeyEventKind::Press);
        if should_process_key_event(&press) {
            let _ = app.handle_key(press).unwrap();
        }

        let release = key(KeyCode::Down, KeyEventKind::Release);
        if should_process_key_event(&release) {
            let _ = app.handle_key(release).unwrap();
        }

        assert_eq!(app.phase_cursor, 1);
    }

    #[test]
    fn enter_on_primary_model_opens_model_picker() {
        let mut app = test_app();
        app.focus = Focus::Fields;
        app.field_cursor = 1;

        let _ = app.handle_key(key(KeyCode::Enter, KeyEventKind::Press)).unwrap();

        let picker = app.model_picker.as_ref().expect("picker should open");
        assert_eq!(picker.field, Field::PrimaryModel);
        assert_eq!(AVAILABLE_MODELS[picker.cursor], "gemini-3.1-pro-preview");
    }

    #[test]
    fn model_picker_selection_updates_primary_model() {
        let mut app = test_app();
        app.focus = Focus::Fields;
        app.field_cursor = 1;

        let _ = app.handle_key(key(KeyCode::Enter, KeyEventKind::Press)).unwrap();
        app.model_picker.as_mut().unwrap().cursor = 5;
        let _ = app.handle_key(key(KeyCode::Enter, KeyEventKind::Press)).unwrap();

        assert!(app.model_picker.is_none());
        assert_eq!(
            app.config.assignment(SddPhase::Init).primary_model,
            "gemini-3-pro-preview"
        );
        assert!(app.dirty);
    }

    #[test]
    fn custom_model_option_switches_to_edit_mode() {
        let mut app = test_app();
        app.focus = Focus::Fields;
        app.field_cursor = 2;

        let _ = app.handle_key(key(KeyCode::Enter, KeyEventKind::Press)).unwrap();
        app.model_picker.as_mut().unwrap().cursor = AVAILABLE_MODELS.len().saturating_sub(1);
        let _ = app.handle_key(key(KeyCode::Enter, KeyEventKind::Press)).unwrap();

        assert!(app.model_picker.is_none());
        let editing = app.editing.as_ref().expect("custom edit should open");
        assert_eq!(editing.field, Field::FallbackModel);
    }

    #[test]
    fn build_sdd_apply_summary_returns_subagent_style_lines() {
        let summary = ApplySummary {
            agents_path: PathBuf::from("C:/tmp/AGENTS.md"),
            updated_skills: vec![PathBuf::from("a"), PathBuf::from("b")],
            removed_blocks: vec![PathBuf::from("c")],
        };
        let config = AppConfig::default();

        let lines = build_sdd_apply_summary(&summary, &config);

        assert!(lines.iter().any(|line| line.contains("status: applied")));
        assert!(lines.iter().any(|line| line.contains("enabled phases: sdd-explore, sdd-verify")));
        assert!(lines.iter().any(|line| line.contains("skills updated: 2")));
        assert!(lines.iter().any(|line| line.contains("skills cleaned: 1")));
    }
}
