use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct SourceConfig {
    pub resources: Vec<Resource>,
    #[serde(default = "default_cache_dir")]
    pub cache_dir: String,
    #[serde(default = "default_timeout")]
    pub timeout: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Resource {
    pub url: String,
    pub output: String,
    #[serde(default)]
    pub r#type: SourceType,
    #[serde(default = "default_convert")]
    pub convert: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub depth: Option<usize>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceType {
    #[default]
    Http,
    Git,
}

fn default_cache_dir() -> String {
    ".source-cache".into()
}

fn default_timeout() -> u64 {
    30
}

fn default_convert() -> String {
    "markdown".into()
}

pub fn find_sources_file() -> Result<std::path::PathBuf> {
    let candidates = [
        "Sources",
        "sources",
        "Sources.toml",
        "sources.toml",
        ".sources",
        ".sources.toml",
    ];

    for candidate in candidates {
        if Path::new(candidate).exists() {
            return Ok(candidate.into());
        }
    }

    anyhow::bail!(
        "No Sources file found. Looked for: {}",
        candidates.join(", ")
    )
}

pub fn parse_file(path: &Path) -> Result<SourceConfig> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read: {}", path.display()))?;

    let mut config: SourceConfig =
        toml::from_str(&content).with_context(|| format!("Failed to parse: {}", path.display()))?;

    for resource in &mut config.resources {
        if matches!(resource.r#type, SourceType::Http) && resource.convert.is_empty() {
            resource.convert = "markdown".into();
        }
    }

    Ok(config)
}
