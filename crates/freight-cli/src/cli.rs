use clap::{Parser, Subcommand};

use crate::args::new::NewArgs;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Create a new `freight` project
    New(NewArgs),
    /// Initialize a `freight` project in the current dir
    Init,
    /// Build the project
    Build,
    /// Run the project
    Run,
}
