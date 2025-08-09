use crate::cli::{Cli, Commands};
use crate::default::{set_default, use_defaults};
use crate::init::output_init;
use crate::install::{get_arch, get_os, get_version, install_version};
use crate::list::print_versions;
use crate::r#use::get_use;
use crate::uninstall::uninstall;
use clap::Parser;

mod cli;
mod default;
mod init;
mod install;
mod list;
mod uninstall;
mod r#use;

fn main() {
    match handle_cli() {
        Ok(()) => {}
        Err(e) => {
            eprintln!("Failed unexpectedly with error \"{e}\"")
        }
    }
}

#[tokio::main]
async fn handle_cli() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Use {
            candidate,
            vendor,
            version,
        } => {
            get_use(candidate, vendor, version)?;
        }
        Commands::Install {
            candidate,
            vendor,
            version,
            force,
        } => {
            let resp = get_version(
                candidate,
                vendor,
                &format!("{}-{}", get_os()?, get_arch()?),
                version,
            )
            .await?;
            install_version(&resp, *force).await?;
        }
        Commands::Init { shell } => output_init(shell)?,
        Commands::List { all, installed } => print_versions(*all, *installed).await?,
        Commands::Uninstall {
            candidate,
            vendor,
            version,
        } => uninstall(candidate, vendor, version)?,
        Commands::Default {
            candidate,
            vendor,
            version,
        } => set_default(candidate, vendor, version)?,
        Commands::UseDefault => use_defaults()?,
    }

    Ok(())
}
