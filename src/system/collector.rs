use anyhow::Result;
use sysinfo::{Disks, System};

use super::platform::{PlatformInfo, collect_platform};

/// Live system and disk information collected for the TUI.
///
/// CPU usage requires two refreshes separated by an interval, so the first
/// refresh may report zero until the app loop has refreshed at least twice.
pub struct SystemData {
    pub platform: PlatformInfo,
    pub system: System,
    pub disks: Disks,
}

/// Collects the initial system and disk information for the TUI.
pub fn collect_system_data() -> Result<SystemData> {
    Ok(SystemData {
        platform: collect_platform(),
        system: System::new_all()?,
        disks: Disks::new_with_refreshed_list()?,
    })
}

impl SystemData {
    /// Refreshes the resource information on each event loop cycle.
    pub fn refresh(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
    }
}
