use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum FreightManifestError {
    #[error("failed to read manifest '{}'", path.display())]
    Read { path: PathBuf, source: std::io::Error },
    #[error("failed to parse manifest '{}'", path.display())]
    Parse { path: PathBuf, source: toml::de::Error },
}
