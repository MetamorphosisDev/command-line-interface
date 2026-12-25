pub mod battery;
pub mod cim;
pub mod collector;
pub mod diagnostics;
pub mod hardware;
pub mod metrics;
pub mod platform;
pub mod processes;

pub use collector::{SystemData, collect_system_data};
