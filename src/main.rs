mod app;
mod cli;
mod commands;
mod config;
mod terminal;
mod utils;

fn main() {
    if let Err(error) = app::run() {
        eprintln!("Application error: {error:#}");
        std::process::exit(1);
    }
}
