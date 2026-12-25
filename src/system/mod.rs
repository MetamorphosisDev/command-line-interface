pub mod collector;
pub mod platform;

pub use collector::{SystemData, collect_system_data};
pub use platform::PlatformInfo;
