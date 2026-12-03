mod args;
mod cli;
mod error;

use clap::Parser;
use cli::Cli;
use error::FreightCliError;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        cli::Command::New(_new_args) => {
            anyhow::bail!(FreightCliError::Unimplemented);
        }
        cli::Command::Init => {
            anyhow::bail!(FreightCliError::Unimplemented);
        }
        cli::Command::Build => {
            anyhow::bail!(FreightCliError::Unimplemented);
        }
        cli::Command::Run => {
            anyhow::bail!(FreightCliError::Unimplemented);
        }
    }
}
