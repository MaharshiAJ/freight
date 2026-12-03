use std::{collections::BTreeMap, fs, path::Path, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::error::FreightManifestError;

/// The `Freight.toml` manifest file
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Entries in the `[package]` table
    pub package: Package,
    /// Entries in the `[dependencies]` table
    #[serde(default)]
    pub dependencies: BTreeMap<String, Dependency>,
    /// Entries in the `[dev-dependencies]` table
    #[serde(default, rename = "dev-dependencies")]
    pub dev_dependencies: BTreeMap<String, Dependency>,
}

impl Manifest {
    /// Create a new manifest
    pub fn new(name: String, std: CppStd, version: String) -> Self {
        Self {
            package: Package { name, standard: std, version },
            dependencies: BTreeMap::new(),
            dev_dependencies: BTreeMap::new(),
        }
    }

    /// Load the manifest from a file
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, FreightManifestError> {
        let p = path.as_ref();

        let contents = fs::read_to_string(p)
            .map_err(|e| FreightManifestError::Read { path: p.to_path_buf(), source: e })?;

        contents
            .parse()
            .map_err(|e| FreightManifestError::Parse { path: p.to_path_buf(), source: e })
    }
}

impl FromStr for Manifest {
    type Err = toml::de::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        toml::from_str(s)
    }
}

/// The `[package]` table
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    /// The name of the project
    pub name: String,
    /// The c++ standard the project will use
    #[serde(default)]
    pub standard: CppStd,
    /// The semver version of the project
    pub version: String,
}

/// The c++ standard to use, defaults to c++ 20
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CppStd {
    #[serde(rename = "c++11")]
    Cpp11,
    #[serde(rename = "c++14")]
    Cpp14,
    #[serde(rename = "c++17")]
    Cpp17,
    #[serde(rename = "c++20")]
    #[default]
    Cpp20,
    #[serde(rename = "c++23")]
    Cpp23,
}

/// For now
pub type Dependency = String;

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
    [package]
    name = "hello"
    version = "0.1.0"
    standard = "c++20"

    [dependencies]
    fmt = "11"

    [dev-dependencies]
    catch2 = "3"
    "#;

    #[test]
    fn test_parsing_manifest_from_str() {
        let manifest: Manifest = MANIFEST.parse().unwrap();

        let mut expected = Manifest::new("hello".to_owned(), CppStd::Cpp20, "0.1.0".to_owned());
        expected.dependencies.insert("fmt".to_owned(), "11".to_owned());
        expected.dev_dependencies.insert("catch2".to_owned(), "3".to_owned());

        assert_eq!(manifest, expected);
    }

    #[test]
    fn test_parsing_manifest_from_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Freight.toml");
        fs::write(&path, MANIFEST).unwrap();

        let manifest = Manifest::from_path(&path).unwrap();

        assert_eq!(manifest, MANIFEST.parse().unwrap());
    }

    #[test]
    fn test_invalid_file_is_parse_err() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Freight.toml");
        fs::write(&path, "[package]\nname = 1").unwrap();

        let err = Manifest::from_path(&path).unwrap_err();

        assert!(matches!(err, FreightManifestError::Parse { .. }));
    }

    #[test]
    fn test_missing_file_is_read_err() {
        let err = Manifest::from_path("does/not/exist/Freight.toml").unwrap_err();

        assert!(matches!(err, FreightManifestError::Read { .. }));
    }
}
