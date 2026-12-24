use anyhow::Result;
use clap::Parser;

use crate::{
    cli::{Cli, Commands},
    config::{APP_AUTHOR, APP_NAME, APP_VERSION},
    terminal::dashboard,
};

pub fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        None => dashboard::run_welcome(),

        Some(Commands::Dashboard) => dashboard::run(),

        Some(Commands::System) => dashboard::run_system(),

        Some(Commands::About) => {
            println!("{APP_NAME}");
            println!("Version: {APP_VERSION}");
            println!("Author: {APP_AUTHOR}");
            println!("System Information & Monitoring Utility");

            Ok(())
        }

        Some(Commands::Version) => {
            println!("{APP_NAME} {APP_VERSION}");
            Ok(())
        }
    }
}
