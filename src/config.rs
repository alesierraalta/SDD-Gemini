use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::phases::SddPhase;

const CONFIG_FILE_NAME: &str = "config.toml";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PhaseAssignment {
    pub enabled: bool,
    pub primary_model: String,
    pub fallback_model: String,
    pub prompt_placeholder: String,
    pub use_stdin_handoff: bool,
}

impl Default for PhaseAssignment {
    fn default() -> Self {
        Self {
            enabled: false,
            primary_model: "gemini-3.1-pro-preview".to_string(),
            fallback_model: "gemini-3-flash-preview".to_string(),
            prompt_placeholder: " ".to_string(),
            use_stdin_handoff: true,
        }
    }
}

/// Main configuration registry for Phase-Terminal. Holds assignment profiles mapped by SDD key.

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    pub phases: BTreeMap<String, PhaseAssignment>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut phases = BTreeMap::new();
        for phase in SddPhase::ALL {
            phases.insert(phase.meta().key.to_string(), default_assignment_for(phase));
        }
        Self { phases }
    }
}

impl AppConfig {
    pub fn normalized(mut self) -> Self {
        for phase in SddPhase::ALL {
            self.phases
                .entry(phase.meta().key.to_string())
                .or_insert_with(|| default_assignment_for(phase));
        }
        self
    }

    pub fn assignment(&self, phase: SddPhase) -> PhaseAssignment {
        self.phases
            .get(phase.meta().key)
            .cloned()
            .unwrap_or_else(|| default_assignment_for(phase))
    }

    pub fn set_assignment(&mut self, phase: SddPhase, assignment: PhaseAssignment) {
        self.phases.insert(phase.meta().key.to_string(), assignment);
    }
}

fn default_assignment_for(phase: SddPhase) -> PhaseAssignment {
    PhaseAssignment {
        enabled: matches!(phase, SddPhase::Explore | SddPhase::Verify),
        ..PhaseAssignment::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigStore {
    path: PathBuf,
}

impl ConfigStore {
    pub fn try_default() -> Result<Self, ConfigError> {
        let dirs = ProjectDirs::from("dev", "gentleman-programming", "sdd-gemini-phase-terminal")
            .ok_or(ConfigError::ConfigDirectoryUnavailable)?;
        Ok(Self {
            path: dirs.config_dir().join(CONFIG_FILE_NAME),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<AppConfig, ConfigError> {
        if !self.path.exists() {
            return Ok(AppConfig::default());
        }

        let raw = fs::read_to_string(&self.path).map_err(|source| ConfigError::Io {
            path: self.path.clone(),
            source,
        })?;
        let config = toml::from_str::<AppConfig>(&raw)
            .map_err(|source| ConfigError::Deserialize { source })?;
        Ok(config.normalized())
    }

    pub fn save(&self, config: &AppConfig) -> Result<(), ConfigError> {
        let content = toml::to_string_pretty(&config.clone().normalized())
            .map_err(|source| ConfigError::Serialize { source })?;

        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }

        fs::write(&self.path, content).map_err(|source| ConfigError::Io {
            path: self.path.clone(),
            source,
        })?;
        Ok(())
    }
}

#[derive(Debug)]
pub enum ConfigError {
    ConfigDirectoryUnavailable,
    Io { path: PathBuf, source: io::Error },
    Serialize { source: toml::ser::Error },
    Deserialize { source: toml::de::Error },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConfigDirectoryUnavailable => write!(f, "config directory unavailable"),
            Self::Io { path, source } => write!(f, "IO error at {}: {source}", path.display()),
            Self::Serialize { source } => write!(f, "failed to serialize config: {source}"),
            Self::Deserialize { source } => write!(f, "failed to parse config: {source}"),
        }
    }
}

impl std::error::Error for ConfigError {}
