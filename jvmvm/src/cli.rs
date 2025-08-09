use crate::init::Shell;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Use {
        candidate: String,
        vendor: String,
        version: String,
    },
    Install {
        candidate: String,
        vendor: String,
        version: String,
        #[arg(short, long)]
        force: bool,
    },
    Init {
        shell: Shell,
    },
    List {
        #[arg(short, long)]
        all: bool,
        #[arg(short, long)]
        installed: bool,
    },
    Uninstall {
        candidate: String,
        vendor: String,
        version: String,
    },
    Default {
        candidate: String,
        vendor: String,
        version: String,
    },
    UseDefault,
}
