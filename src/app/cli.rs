use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "command-line",
    version,
    about = "System Information & Monitoring Utility"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Dashboard,
    System,
    About,
    Version,
}
