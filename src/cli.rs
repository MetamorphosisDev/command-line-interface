
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "command-line",
    version,
    about = "A modern and minimalist command-line application",
    long_about = None
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Display application information
    About,

    /// Display application version
    Version,
}
