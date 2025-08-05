use clap::{Parser, Subcommand};
use crate::init::Shell;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Commands
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    Use {
        candidate: String,
        vendor: String,
        version: String
    },
    Install {
        candidate: String,
        vendor: String,
        version: String
    },
    Init {
        shell: Shell
    }
}