use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "command-line",
    version,
    about = "A simple toolkit for developers"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Open the interactive dashboard
    Dashboard,

    /// Display application information
    About,

    /// Display application version
    Version,
}
