mod components;
pub mod diagnostics;
pub mod os_firmware;
mod overview;

pub use diagnostics::render_diagnostics_page;
pub use os_firmware::render_os_firmware_page;
pub use overview::render_system;
