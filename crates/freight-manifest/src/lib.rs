mod deps;
mod error;
mod manifest;

pub use deps::{Dependency, DetailedDependency};
pub use error::FreightManifestError;
pub use manifest::{CppStd, Manifest, Package};
