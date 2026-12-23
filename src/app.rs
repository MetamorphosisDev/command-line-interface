use anyhow::Result;
use clap::Parser;

use crate::cli::{Cli, Commands};
use crate::config::{APP_AUTHOR, APP_NAME, APP_VERSION, AppConfig};
use crate::terminal::{banner, dashboard};

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    let config = AppConfig::default();

    match cli.command {
        Some(Commands::About) => {
            if config.show_banner {
                banner::display()?;
            }

            println!("{APP_NAME}");
            println!("Author: {APP_AUTHOR}");
        }

        Some(Commands::Version) => {
            println!("{APP_NAME} v{APP_VERSION}");
        }

        None => {
            dashboard::run()?;
        }
    }

    Ok(())
}
