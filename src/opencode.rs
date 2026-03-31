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

/// Data structure representing application-wide state.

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

        // Global-only resolution by design.
        // This tool NEVER searches the current project for `.opencode` roots.
        // It only patches the user-level OpenCode installation.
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
        "Enabled phases are Gemini-managed: they run Gemini first and fall back to normal SDD if Gemini fails.".to_string(),
        "Disabled phases remain plain SDD with no Gemini injection.".to_string(),
        "Configured phases keep the original SDD contract, persistence rules, execution order, and return format.".to_string(),
        "Gemini is injected only as Step 0 draft generation via direct terminal CLI using shell-safe stdin handoff for the COMPLETE launch prompt.".to_string(),
        "Do not interpolate the full launch prompt directly into the shell command.".to_string(),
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
    let phase_key = phase.meta().key;
    format!(
        "{SKILL_START}\n### Step 0: Gemini Phase Draft\n\nWhen this phase is enabled for Gemini, run Gemini first for `{phase_key}` using direct terminal CLI with a shell-safe stdin handoff for the COMPLETE launch prompt: `gemini -m {primary} -p \"{prompt}\"`. Do NOT interpolate the full launch prompt directly into the shell command. If Gemini returns a capacity failure such as `429 RESOURCE_EXHAUSTED` or `MODEL_CAPACITY_EXHAUSTED`, retry Step 0 once using the same stdin handoff with `gemini -m {fallback} -p \"{prompt}\"`. You MUST capture Gemini's response and use it as the PRIMARY draft and visible backbone of your {output_label}. If Gemini is unavailable or both model attempts fail, continue with the normal SDD flow for `{phase_key}` and explicitly report that Gemini failed before fallback. After Step 0 (successful or failed), continue the original SDD flow for this phase unchanged: keep the same retrieval rules, persistence contract, execution order, verification requirements, and return format already defined in this skill. Use Gemini quota from the terminal, but preserve the exact SDD lifecycle semantics of `{phase_key}`.\n{SKILL_END}",
        phase_key = phase_key,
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("{name}-{stamp}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    fn temp_paths(root: &Path) -> OpencodePaths {
        OpencodePaths {
            agents_path: root.join(".config").join("opencode").join("AGENTS.md"),
            config_skills_root: root.join(".config").join("opencode").join("skills"),
            mirror_skills_root: root.join(".opencode").join("skills"),
        }
    }

    #[test]
    fn replace_or_append_block_replaces_existing_managed_block() {
        let existing = format!(
            "before\n{start}\nold block\n{end}\nafter\n",
            start = AGENTS_START,
            end = AGENTS_END
        );
        let replacement = format!("{AGENTS_START}\nnew block\n{AGENTS_END}");

        let updated = replace_or_append_block(&existing, AGENTS_START, AGENTS_END, &replacement);

        assert!(updated.contains("new block"));
        assert!(!updated.contains("old block"));
        assert!(updated.starts_with("before"));
        assert!(updated.contains("after"));
    }

    #[test]
    fn upsert_skill_block_inserts_before_step_one() {
        let existing = "## What to Do\n\n### Step 1: Load Skills\nFollow the rules.\n";
        let assignment = PhaseAssignment::default();

        let updated = upsert_skill_block(existing, SddPhase::Explore, &assignment);

        let step0 = updated.find("### Step 0: Gemini Phase Draft").unwrap();
        let step1 = updated.find("### Step 1: Load Skills").unwrap();
        assert!(step0 < step1);
        assert!(updated.contains("gemini -m gemini-3.1-pro-preview -p \" \""));
        assert!(updated.contains("continue with the normal SDD flow for `sdd-explore` and explicitly report that Gemini failed before fallback"));
        assert!(updated.contains("continue the original SDD flow for this phase unchanged"));
        assert!(updated.contains("preserve the exact SDD lifecycle semantics of `sdd-explore`"));
    }

    #[test]
    fn remove_block_strips_managed_section_and_keeps_tail() {
        let existing = format!(
            "intro\n\n{start}\nmanaged\n{end}\n\nrest\n",
            start = SKILL_START,
            end = SKILL_END
        );

        let updated = remove_block(&existing, SKILL_START, SKILL_END);

        assert!(!updated.contains("managed"));
        assert!(updated.contains("intro"));
        assert!(updated.contains("rest"));
    }

    #[test]
    fn apply_config_updates_agents_and_enabled_phase_skills() {
        let root = unique_temp_dir("sdd-gemini-phase-terminal-apply-enabled");
        let paths = temp_paths(&root);
        write(&paths.agents_path, "# AGENTS\n");

        let explore_config = paths.config_skills_root.join("sdd-explore").join("SKILL.md");
        let explore_mirror = paths.mirror_skills_root.join("sdd-explore").join("SKILL.md");
        write(&explore_config, "## What to Do\n\n### Step 1: Load Skills\n");
        write(&explore_mirror, "## What to Do\n\n### Step 1: Load Skills\n");

        let mut config = AppConfig::default();
        let mut assignment = config.assignment(SddPhase::Explore);
        assignment.enabled = true;
        assignment.primary_model = "gemini-test-pro".to_string();
        assignment.fallback_model = "gemini-test-flash".to_string();
        config.set_assignment(SddPhase::Explore, assignment);

        let summary = apply_config(&paths, &config).unwrap();
        let agents = fs::read_to_string(&paths.agents_path).unwrap();
        let config_skill = fs::read_to_string(&explore_config).unwrap();
        let mirror_skill = fs::read_to_string(&explore_mirror).unwrap();

        assert!(agents.contains("Managed SDD Gemini Routing"));
        assert!(agents.contains("Enabled phases are Gemini-managed: they run Gemini first and fall back to normal SDD if Gemini fails"));
        assert!(agents.contains("Disabled phases remain plain SDD with no Gemini injection"));
        assert!(agents.contains("keep the original SDD contract, persistence rules, execution order, and return format"));
        assert!(agents.contains("`sdd-explore` -> primary `gemini-test-pro` -> fallback `gemini-test-flash`"));
        assert!(config_skill.contains("### Step 0: Gemini Phase Draft"));
        assert!(config_skill.contains("gemini -m gemini-test-pro -p \" \""));
        assert!(config_skill.contains("continue with the normal SDD flow for `sdd-explore` and explicitly report that Gemini failed before fallback"));
        assert!(config_skill.contains("preserve the exact SDD lifecycle semantics of `sdd-explore`"));
        assert!(mirror_skill.contains("gemini -m gemini-test-flash -p \" \""));
        assert_eq!(summary.updated_skills.len(), 2);
    }

    #[test]
    fn apply_config_removes_managed_blocks_for_disabled_phase() {
        let root = unique_temp_dir("sdd-gemini-phase-terminal-apply-disabled");
        let paths = temp_paths(&root);
        write(&paths.agents_path, "# AGENTS\n");

        let verify_config = paths.config_skills_root.join("sdd-verify").join("SKILL.md");
        let verify_mirror = paths.mirror_skills_root.join("sdd-verify").join("SKILL.md");
        let managed = format!(
            "intro\n\n{start}\nmanaged verify\n{end}\n\n### Step 1: Load Skills\n",
            start = SKILL_START,
            end = SKILL_END
        );
        write(&verify_config, &managed);
        write(&verify_mirror, &managed);

        let mut config = AppConfig::default();
        let mut assignment = config.assignment(SddPhase::Verify);
        assignment.enabled = false;
        config.set_assignment(SddPhase::Verify, assignment);

        let summary = apply_config(&paths, &config).unwrap();
        let config_skill = fs::read_to_string(&verify_config).unwrap();
        let mirror_skill = fs::read_to_string(&verify_mirror).unwrap();

        assert!(!config_skill.contains("managed verify"));
        assert!(!mirror_skill.contains("managed verify"));
        assert_eq!(summary.removed_blocks.len(), 2);
    }
}
