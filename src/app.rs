
use anyhow::Result;
use clap::Parser;

use crate::cli::{Cli, Commands};
use crate::config::{AppConfig, APP_NAME, APP_VERSION};
use crate::terminal::banner;

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    let config = AppConfig::default();

    if config.show_banner {
        banner::display()?;
    }

    match cli.command {
        Some(Commands::About) => {
            println!("{APP_NAME}");
            println!("Author: Metamorphosis Dev");
        }

        Some(Commands::Version) => {
            println!("{APP_NAME} v{APP_VERSION}");
        }

        None => {
            println!("Welcome to {APP_NAME}!");
            println!("Use --help to see available commands.");
        }
    }

    Ok(())
}
