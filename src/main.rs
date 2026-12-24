mod app;
mod config;
mod features;
mod system;
mod ui;
mod utils;

fn main() {
    if let Err(error) = app::run() {
        eprintln!("Application error: {error:#}");
        std::process::exit(1);
    }
}
