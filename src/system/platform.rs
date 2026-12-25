use sysinfo::System;

use crate::utils::format::format_uptime;

/// Relatively static OS information, collected at startup and reused.
///
/// `uptime` is the only value that changes; it is kept out of the static
/// set and refreshed on demand with a cheap `System::uptime()` call.
#[derive(Debug, Clone)]
pub struct PlatformInfo {
    pub os_name: String,
    pub os_version: String,
    pub hostname: String,
    pub kernel: String,
    pub architecture: String,
}

/// Dynamic per-tick system figures.
#[derive(Debug, Clone)]
pub struct PlatformMetrics {
    /// Uptime formatted as "Xd Yh Zm".
    pub uptime: String,
}

/// Collects the one-time static platform information.
pub fn collect_platform() -> PlatformInfo {
    PlatformInfo {
        os_name: System::name().unwrap_or_else(|_| "Unknown".to_string()),
        os_version: System::os_version().unwrap_or_else(|_| "Unknown".to_string()),
        hostname: System::host_name().unwrap_or_else(|_| "Unknown".to_string()),
        kernel: System::kernel_version().unwrap_or_else(|_| "Unknown".to_string()),
        architecture: System::cpu_arch(),
    }
}

/// Refreshes the dynamic platform figures.
pub fn collect_platform_metrics() -> PlatformMetrics {
    PlatformMetrics {
        uptime: System::uptime()
            .map(format_uptime)
            .unwrap_or_else(|_| "Unknown".to_string()),
    }
}
