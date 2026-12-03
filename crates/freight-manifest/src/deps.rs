use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Dependency {
    /// `fmt = "11"`
    Simple(String),
    /// ```toml
    /// spdlog = { git = "https://github.com/gabime/spdlog", tag = "v1.14.1" }
    /// ```
    Detailed(DetailedDependency),
}

/// A dependency's table form, as written in `Freight.toml`
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetailedDependency {
    /// Version requirement for a registry dependency
    pub version: Option<String>,
    /// Git repository url
    pub git: Option<String>,
    /// Git branch to use
    pub branch: Option<String>,
    /// Git tag to use
    pub tag: Option<String>,
    /// Git commit to use
    pub rev: Option<String>,
    /// Local path, relative to the manifest
    pub path: Option<PathBuf>,
}
