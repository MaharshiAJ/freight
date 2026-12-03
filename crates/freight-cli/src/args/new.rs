use std::path::PathBuf;

use clap::{Args, ValueEnum};

#[derive(Debug, Args)]
pub(crate) struct NewArgs {
    /// Directory (and default package name) for the new project
    pub path: PathBuf,
    /// C++ standard to use
    #[arg(default_value = "20")]
    pub std: CppStd,
    /// Create a library instead of a binary
    #[arg(long, conflicts_with = "bin")]
    pub lib: bool,
    /// Create a binary instead of a library
    #[arg(long, conflicts_with = "lib")]
    pub bin: bool,
    /// Name the package something other than the file name from the path
    #[arg(long)]
    pub name: Option<String>,
    /// Version control system to initalize
    pub version_control: Option<VersionControl>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum CppStd {
    #[value(name = "11")]
    Cpp11,
    #[value(name = "14")]
    Cpp14,
    #[value(name = "17")]
    Cpp17,
    #[value(name = "20")]
    Cpp20,
    #[value(name = "23")]
    Cpp23,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum VersionControl {
    Git,
    None,
}
