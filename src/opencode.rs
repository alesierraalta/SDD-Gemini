use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::{AppConfig, PhaseAssignment};
use crate::phases::SddPhase;

const AGENTS_START: &str = "<!-- sdd-gemini-phase-terminal:start -->";
const AGENTS_END: &str = "<!-- sdd-gemini-phase-terminal:end -->";
const SKILL_START: &str = "<!-- sdd-gemini-phase-terminal:start -->";
const SKILL_END: &str = "<!-- sdd-gemini-phase-terminal:end -->";

#[derive(Debug, Clone)]
pub struct ApplySummary {
    pub agents_path: PathBuf,
    pub updated_skills: Vec<PathBuf>,
    pub removed_blocks: Vec<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct OpencodePaths {
    pub agents_path: PathBuf,
    pub config_skills_root: PathBuf,
    pub mirror_skills_root: PathBuf,
}

impl OpencodePaths {
    pub fn try_default() -> Result<Self, ApplyError> {
        let home = directories::BaseDirs::new()
            .ok_or(ApplyError::HomeDirectoryUnavailable)?
            .home_dir()
            .to_path_buf();

        Ok(Self {
            agents_path: home.join(".config").join("opencode").join("AGENTS.md"),
            config_skills_root: home.join(".config").join("opencode").join("skills"),
            mirror_skills_root: home.join(".opencode").join("skills"),
        })
    }
}

pub fn apply_config(paths: &OpencodePaths, config: &AppConfig) -> Result<ApplySummary, ApplyError> {
    update_agents(&paths.agents_path, config)?;

    let mut updated_skills = Vec::new();
    let mut removed_blocks = Vec::new();

    for phase in SddPhase::ALL {
        let assignment = config.assignment(phase);
        for skill_path in skill_paths_for_phase(paths, phase) {
            if !skill_path.exists() {
                continue;
            }

            let changed = update_skill_file(&skill_path, phase, &assignment)?;
            if assignment.enabled {
                if changed {
                    updated_skills.push(skill_path.clone());
                }
            } else if changed {
                removed_blocks.push(skill_path.clone());
            }
        }
    }

    Ok(ApplySummary {
        agents_path: paths.agents_path.clone(),
        updated_skills,
        removed_blocks,
    })
}

fn skill_paths_for_phase(paths: &OpencodePaths, phase: SddPhase) -> [PathBuf; 2] {
    let name = phase.meta().key;
    [
        paths.config_skills_root.join(name).join("SKILL.md"),
        paths.mirror_skills_root.join(name).join("SKILL.md"),
    ]
}

fn update_agents(path: &Path, config: &AppConfig) -> Result<(), ApplyError> {
    let existing = fs::read_to_string(path).map_err(|source| ApplyError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let managed = render_agents_block(config);
    let updated = replace_or_append_block(&existing, AGENTS_START, AGENTS_END, &managed);

    fs::write(path, updated).map_err(|source| ApplyError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(())
}

fn update_skill_file(
    path: &Path,
    phase: SddPhase,
    assignment: &PhaseAssignment,
) -> Result<bool, ApplyError> {
    let existing = fs::read_to_string(path).map_err(|source| ApplyError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let updated = if assignment.enabled {
        upsert_skill_block(&existing, phase, assignment)
    } else {
        remove_block(&existing, SKILL_START, SKILL_END)
    };

    if updated == existing {
        return Ok(false);
    }

    fs::write(path, updated).map_err(|source| ApplyError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(true)
}

fn render_agents_block(config: &AppConfig) -> String {
    let mut lines = vec![
        AGENTS_START.to_string(),
        "## Managed SDD Gemini Routing".to_string(),
        "".to_string(),
        "This block is managed by `sdd-gemini-phase-terminal`.".to_string(),
        "Configured phases use shell-safe stdin handoff for the COMPLETE launch prompt and must not interpolate the full prompt directly into the shell command.".to_string(),
        "".to_string(),
    ];

    let enabled: Vec<_> = SddPhase::ALL
        .into_iter()
        .filter_map(|phase| {
            let assignment = config.assignment(phase);
            assignment.enabled.then_some((phase, assignment))
        })
        .collect();

    if enabled.is_empty() {
        lines.push("- No SDD phases are currently Gemini-managed.".to_string());
    } else {
        lines.push("- Enabled phases:".to_string());
        for (phase, assignment) in enabled {
            lines.push(format!(
                "  - `{}` -> primary `{}` -> fallback `{}`",
                phase.meta().key,
                assignment.primary_model,
                assignment.fallback_model
            ));
        }
    }

    lines.push("".to_string());
    lines.push(AGENTS_END.to_string());
    lines.join("\n")
}

fn upsert_skill_block(existing: &str, phase: SddPhase, assignment: &PhaseAssignment) -> String {
    let block = render_skill_block(phase, assignment);

    if existing.contains(SKILL_START) && existing.contains(SKILL_END) {
        return replace_or_append_block(existing, SKILL_START, SKILL_END, &block);
    }

    if let Some(index) = existing.find("### Step 1:") {
        let mut result = String::with_capacity(existing.len() + block.len() + 2);
        result.push_str(&existing[..index]);
        if !existing[..index].ends_with("\n\n") {
            result.push('\n');
        }
        result.push_str(&block);
        result.push_str("\n\n");
        result.push_str(&existing[index..]);
        return result;
    }

    if let Some(index) = existing.find("## What to Do") {
        if let Some(line_end) = existing[index..].find('\n') {
            let split = index + line_end + 1;
            let mut result = String::with_capacity(existing.len() + block.len() + 2);
            result.push_str(&existing[..split]);
            result.push('\n');
            result.push_str(&block);
            result.push_str("\n\n");
            result.push_str(&existing[split..]);
            return result;
        }
    }

    format!("{existing}\n\n{block}\n")
}

fn render_skill_block(phase: SddPhase, assignment: &PhaseAssignment) -> String {
    let output_label = phase.meta().output_label;
    format!(
        "{SKILL_START}\n### Step 0: Gemini Phase Draft\n\nBefore any other work, execute Gemini using a shell-safe stdin handoff for the COMPLETE launch prompt with `gemini -m {primary} -p \"{prompt}\"`. Do NOT interpolate the full launch prompt directly into the shell command. If Gemini returns a capacity failure such as `429 RESOURCE_EXHAUSTED` or `MODEL_CAPACITY_EXHAUSTED`, retry Step 0 once using the same stdin handoff with `gemini -m {fallback} -p \"{prompt}\"`. You MUST capture Gemini's response and use it as the PRIMARY draft and visible backbone of your {output_label}. Then validate and refine that draft against the real codebase while following every rule in this skill. If Gemini is unavailable or both model attempts fail, continue normally and mention the failure in your returned risks/notes.\n{SKILL_END}",
        primary = assignment.primary_model,
        fallback = assignment.fallback_model,
        prompt = assignment.prompt_placeholder,
        output_label = output_label,
    )
}

fn replace_or_append_block(existing: &str, start: &str, end: &str, replacement: &str) -> String {
    if let (Some(start_index), Some(end_index)) = (existing.find(start), existing.find(end)) {
        let mut result = String::new();
        result.push_str(&existing[..start_index]);
        result.push_str(replacement);
        result.push_str(&existing[end_index + end.len()..]);
        return result;
    }

    if existing.ends_with('\n') {
        format!("{existing}\n{replacement}\n")
    } else {
        format!("{existing}\n\n{replacement}\n")
    }
}

fn remove_block(existing: &str, start: &str, end: &str) -> String {
    if let (Some(start_index), Some(end_index)) = (existing.find(start), existing.find(end)) {
        let mut result = String::new();
        result.push_str(existing[..start_index].trim_end_matches('\n'));
        let tail = &existing[end_index + end.len()..];
        if !tail.trim().is_empty() {
            result.push_str("\n\n");
            result.push_str(tail.trim_start_matches('\n'));
        } else {
            result.push('\n');
        }
        return result;
    }
    existing.to_string()
}

#[derive(Debug)]
pub enum ApplyError {
    HomeDirectoryUnavailable,
    Io { path: PathBuf, source: io::Error },
}

impl fmt::Display for ApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HomeDirectoryUnavailable => write!(f, "home directory unavailable"),
            Self::Io { path, source } => write!(f, "IO error at {}: {source}", path.display()),
        }
    }
}

impl std::error::Error for ApplyError {}
