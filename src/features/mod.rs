pub mod about;
pub mod commands;
pub mod dashboard;
pub mod system;

pub use about::render_about_page;
pub use commands::render_commands_page;
pub use dashboard::render_dashboard;
pub use dashboard::render_welcome;
pub use system::render_system;
