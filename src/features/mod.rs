pub mod about;
pub mod commands;
pub mod cpu;
pub mod dashboard;
pub mod memory;
pub mod storage;
pub mod system;

pub use about::render_about_page;
pub use commands::render_commands_page;
pub use cpu::render_cpu_page;
pub use dashboard::render_dashboard;
pub use dashboard::render_welcome;
pub use memory::render_memory_page;
pub use storage::render_storage_page;
pub use system::render_system;
