use anyhow::Result;
use clap::Parser;

use crate::{
    app::cli::{Cli, Commands},
    config::{APP_AUTHOR, APP_NAME, APP_VERSION},
    ui::navigation::Page,
};

use super::tui;

/// Parses the command line and routes it to the matching application page.
pub fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        None => tui::run_with_page(Page::Welcome),

        Some(Commands::Dashboard) => tui::run_with_page(Page::Dashboard),

        Some(Commands::System) => tui::run_with_page(Page::System),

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
